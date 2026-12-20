# 待修专项第 454–457 轮（D91 门中只读待命 + R15 发布终态 + R16 收口核对；无新代码）（2026-12-20）

> 修复 AI 新窗口（423–462）第 32–35 轮；项目 **312–315/320**；goal 轮次头 32–35/40。
> 无源码/测试变更 → 修复 AI 计数不变；**R16 测试数不变（扩展/翻转既有 3 项）→ 仍 1640**。
> **D91 合规**：454 非门窗口（R16 未进 precheck 前）待命未提交；455 起至 456 主线 R16 门中（`LOCK: mainline R16 门中 16:57:10` + cargo/qemu）**只读待命**：未跑 Cargo、未提交、未改共享文件；457 门结束/锁释放（非门窗口）补记并提交本窗口观察。

## 1. R15 发布终态（已确认）

- `a2b9877`（R15 收口）**success**（09:05:48）→ **dev-latest 一致于 `a2b9877`**（`09:05:42Z`：SHA256SUMS 09:05:42、win 09:05:39、linux 09:01:02）；`784c3c9`/`0ef5329`/`c3bc048`/`73a93da`/`44b338f`/`c998360` 亦 success。
- 该 run 自 08:53:35 起至 09:05:48 ≈12min（比此前 5–8min 久，最终成功；此前观察到的 in_progress 偏久已闭环）。
- 发布链已到 R15 收口（含修复 AI 423–432、R11–R15）。

## 2. R16 收口（只读核对；主线文件未触碰）

- **R16 `cfd97c6`**（9 文件 +182/−43）+ 收口 `ad47ba0`：**GAP-07 第十刀/GL-04d——32 位切片胖指针修复**：
  - `emit.rs` `Rvalue::Aggregate` 最前加胖指针聚合分支（`Slice`/`Str`/`UserSlice`/`Ref{Slice|Str}` 且 2 字段）→ `alloca { i8*, i64 }, align 8`（**16B**；不再 8B 布局）；ptr@0 align 8；len@8 按 i64（32 位 i32 先 zext；64 位与旧等价，宿主不变）；
  - 修复 R15 发现的 load 12B 越界读 8B alloca → LLVM `-O1+` UB/空串口（R14 字节级 API/切片缓冲在 32 位 `-O1+` 不可用）；
  - riscv32 QEMU 源扩到栈切片 + `&mut [u8]` 缓冲 + 字节级 `*_checked`（base>2^31 / end>2^31 / len>缓冲 → -1 不 deref、零长 0、空指针 -1、切片 0x7FFFFFF8 len8 在/len16 不在、cap derive 0..8 有效/0..16 panic）→ 五档 `-O0..-Os` 串口 AP；
  - R15 pin 翻转为 `riscv32_slice_fat_pointer_uses_llvm_typed_slot`（16B 槽/zext/i64 store/load `{i8*,i64}`/alloca i8,i64 8 计数==1）；
  - 诊断码仍 **102**；无新内建；**测试数不变 1640**（扩展/翻转既有 `user_addr_limit_32` 3 项；定向 3/3，2.49s）。
- **precheck 1**（16:57:14–17:02:12，≈298s）：69 行 / **937 passed** / 0 failed / 1 ignored（同 R15 组件集）；musl/crates/bin 68/lanc/clippy/fmt 全 0。
- **官方门尝试 1 通过**（17:02:12–17:15:16，≈784.1s；开跑 `c97ef98`（449–453 观察 + R15 收口；树含 R16 未提交改动；门中修复 AI 只读 → 窗内无提交）+R16）：**exit 0 / 1640 passed / 0 failed / 6 ignored / 136 行 / 784.1s / QUALITY GATE PASSED / 门后孤儿 0**；`checks` 383/1 ignored、`cli` 64、`bin` 68、`dap` 107、`lsp` 8、`fmt` 7、`test_cmd` 26、`conformance` 15（完整）、`array_init` 2、`user_overlap_addr` 2、`user_bytes_checked` 2、`user_addr_limit_32` 3、`replace_swap` 2、`partial_init` 2、`init_flow` 2、`field_moves` 3、`const_static_repair` 5；QEMU boot smoke + H1 fuzz；fmt/clippy 0、musl 过。
- P-51：窗内无提交（D91 门中）→ 无需 P-51 复跑；**最终 1640 = 门 1640 + 0**（测试数不变）；**D91 实测：precheck 1 + 门 1，无重试/无并发 flake**（连续 R12–R16 五轮各 1 次过）；**R1–R16 完成，下一轮 R17/40**。
- R16 边界/后续（主线，如实）：本轮只修胖指针聚合（ptr+usize 的切片/`&str`/`UserSlice`）；**32 位仍不完整（R17+）**：`String`/`Vec`/`HashMap`（LLVM `{i8*,i64,i64}`/`{ptr,i64,i64}` 20–24B vs 布局 12B）与含切片/`UserSlice`/`String`/`Vec` 字段的 struct/array（布局 32 位尺寸 vs LLVM 字段 16/24B）→ 32 位未验证/应视为不支持；32 位 QEMU 不触碰低地址用户内存（`user_copy_*` min 夹取对 in-range 低地址会 deref，未跑）；仍无页表/CR3/映射权限/硬件 EFAULT/TOCTOU/DMA/`cap_revoke_all(domain)`/跨包域/syscall 边界/validate；不实现 FnMut/FnOnce、Box 字段、for 借用、循环携带初始化、线程/锁/SMP/litmus、OQ-U-07/08/09（D90：全部 1.0 必做）；**GAP-07 仍 🟡**；**Gate-L 未过、无发布**；诊断码 102。

## 3. 待修清单核对（17:17）

- R16 收口**未新增待修**（`git diff c97ef98..ad47ba0 -- 待修清单` 为空）；§3.2 可独立项仍归零（DAP 余项=GAP-24/主线；临时目录余项=非 Win/Linux 平台/既有语义；§18.8 外部；UEFI/性能门主线；签名 1.0 不做）——32 位容器/聚合布局缺口由主线在 R17+ 排期（非修复 AI 范围）。
- 454–456 门中/非门只读、未提交；457 非门窗口补记：本证据、索引（454–457 行）、验收 §0.4（17:17 复核）、待修状态块（457=315/320；当前 1640；R16 收口；R17 待命）。

## 4. 计数 / 发布（17:17）

- **当前 1640**（R16 收口口径 = 门 1640 + 0；修复 AI 423–432 贡献 +13、R11 conformance +1、R12 `array_init` +2、R13 `user_overlap_addr` +2、R14 `user_bytes_checked` +2、R15 `user_addr_limit_32` +3、R16 +0）。
- 组件：`checks` 383（1 ignored；384 总）、`cli` 64、`bin` 68、`dap` 107、`conformance` 15、`array_init` 2、`user_overlap_addr` 2、`user_bytes_checked` 2、`user_addr_limit_32` 3、`lsp` 8、`fmt` 7、`test_cmd` 26、`l-frontend` 67、`replace_swap` 2、`partial_init` 2、`init_flow` 2、`field_moves` 3、`const_static_repair` 5；**诊断码 102**；内建名 32（BI-09 函数名 3 个）。
- 下一门 = 1640 + R17 增量。
- 发布：dev-latest 一致于 `a2b9877`（R15 收口，`09:05:42Z`）；R16 `cfd97c6`/`ad47ba0` 推送后 release pending（CI/release 异步）→ 下轮核。

## 5. 下一步

① 每轮先探门状态（D91）：门中只读待命；② 非门窗口：核 R17+ 进展/收口、发布终态、待修新增；有新待修/真 bug/回归即修；③ 补记索引/验收/状态块；持续到额度 320（462 轮，剩 5 轮）用尽。
