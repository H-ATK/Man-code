# 待修专项第 444–448 轮（D91 门中只读待命 + R13 发布终态 + R14 收口核对；无新代码）（2026-12-20）

> 修复 AI 新窗口（423–462）第 22–26 轮；项目 **302–306/320**；goal 轮次头 22–26/40。
> 无源码/测试变更 → 修复 AI 计数不变；**R14 收口带来 `user_bytes_checked` +2** → 当前 **1637**。
> **D91 合规**：444–445 非门窗口（R14 未进 precheck 前）待命未提交；445 起至 447 主线 R14 门中（`LOCK: mainline R14 门中 16:00:29` + cargo/qemu）**只读待命**：未跑 Cargo、未提交、未改共享文件；448 门结束/锁释放（非门窗口）补记并提交本窗口观察。

## 1. R13 发布终态（已确认）

- `0ef5329`（R13 收口）**success**（08:07:06）→ **dev-latest 一致于 `0ef5329`**（`08:07:00Z`：SHA256SUMS 08:06:59、win 08:06:56、linux 08:02:04）；`c3bc048`/`73a93da`/`44b338f`/`c998360` 亦 success。
- 发布链已到 R13 收口（含修复 AI 423–432、R11、R12、R13）。

## 2. R14 收口（只读核对；主线文件未触碰）

- **R14 `4c80ce4`**（21 文件 +1057/−6）+ 收口 `784c3c9`：**GAP-07 第八刀/GL-04d——字节级严格批量 checked 读写** `user_read_bytes_checked(s: UserSlice<u8>, offset: usize, len: usize, out: &mut [u8]) -> i64` / `user_write_bytes_checked(s, offset, len, src: &[u8]) -> i64`（0=成功、-1=算术非法/空指针/越界/重叠，失败不触碰；严格 `offset+len<=s.len` 且 `len<=缓冲.len`（不夹取）；字节单位；helper `@__man_user_read_bytes_chk`/`@__man_user_write_bytes_chk`（逐字节 align 1、`off<=ulen`、`off+len` 不溢出、`len<=klen`、`len=0` 直通、非空、`base<=LIMIT`、addr/end 不回绕、user↔kernel 重叠→-1）；`user_addr_limit` 32 位 2^31/64 位 2^47；必须 unsafe、`#[no_alloc]` 允许、audit `user_copy_sites` 强制理由）；**诊断码仍 102**；内建名仍 32 行（BI-09 新增 2 函数名）；新 `crates/lanc/tests/user_bytes_checked.rs` **2 项**（定向 2/2，6.06s）。
- **precheck 1**（16:00:34–16:06:51，≈377s）：68 行 / **934 passed** / 0 failed / 1 ignored（`user_bytes_checked` 2、`user_overlap_addr` 2、`array_init` 2、`checks` 383/1 ignored、`cli` 64、`test_cmd` 26、`replace_swap` 2、`partial_init` 2、`init_flow` 2、`field_moves` 3、`const_static_repair` 5）；musl/crates/bin 68/lanc/clippy/fmt 全 0。
- **官方门尝试 1 通过**（16:06:51–16:20:20，≈809.3s；开跑 `ec3fd96`（440–443 观察 + R13 收口；树含 R14 未提交改动；门中修复 AI 只读 → 窗内无提交）+R14）：**exit 0 / 1637 passed / 0 failed / 6 ignored / 135 行 / 809.3s / QUALITY GATE PASSED / 门后孤儿 0**；`checks` 383/1 ignored、`cli` 64、`bin` 68、`dap` 107、`lsp` 8、`fmt` 7、`test_cmd` 26、`conformance` 15（完整）、`array_init` 2、`user_overlap_addr` 2、`user_bytes_checked` 2、`replace_swap` 2、`partial_init` 2、`init_flow` 2、`field_moves` 3、`const_static_repair` 5；QEMU boot smoke + H1 fuzz；fmt/clippy 0、musl 过。
- P-51：窗内无提交（D91 门中）→ 无需 P-51 复跑；**最终 1637 = 门 1637 + 0**；**D91 实测：precheck 1 + 门 1，无重试/无并发 flake**（连续 R12/R13/R14 三轮各 1 次过）；**R1–R14 完成，下一轮 R15/40**。
- R14 边界（主线，如实）：仍无页表/映射/权限/硬件 EFAULT/故障处理（算术合法坏地址仍 UB；-1 非硬件 EFAULT）；字节级仅 `u8`（字符串/owned 变体未做）；`offset/len` 字节（非元素）；重叠只检测 user↔kernel；R37 min 夹取语义保留（互补）；32 位只 IR 常量核验（未在 32 位 QEMU 跑用户内存）；未做 validate/页表/CR3/TOCTOU/DMA/`cap_revoke_all(domain)`、跨包域/syscall 边界；不实现 FnMut/FnOnce、Box 字段、for 借用、循环携带初始化、线程/锁/SMP/litmus、OQ-U-07/08/09（D90：全部 1.0 必做）；**GAP-07 仍 🟡**；**Gate-L 未过、无发布**；诊断码 102。

## 3. 待修清单核对（16:24）

- R14 收口**未新增待修**（`git diff ec3fd96..784c3c9 -- 待修清单` 为空）；§3.2 可独立项仍归零（DAP 余项=GAP-24/主线；临时目录余项=非 Win/Linux 平台/既有语义；§18.8 外部；UEFI/性能门主线；签名 1.0 不做）。
- 444–447 门中/非门只读、未提交；448 非门窗口补记：本证据、索引（444–448 行）、验收 §0.4（16:24 复核）、待修状态块（448=306/320；当前 1637；R14 收口；R15 待命）。

## 4. 计数 / 发布（16:24）

- **当前 1637**（R14 收口口径 = 门 1637 + 0；修复 AI 423–432 贡献 +13、R11 conformance +1、R12 `array_init` +2、R13 `user_overlap_addr` +2、R14 `user_bytes_checked` +2）。
- 组件：`checks` 383（1 ignored；384 总）、`cli` 64、`bin` 68、`dap` 107、`conformance` 15、`array_init` 2、`user_overlap_addr` 2、`user_bytes_checked` 2、`lsp` 8、`fmt` 7、`test_cmd` 26、`l-frontend` 67、`replace_swap` 2、`partial_init` 2、`init_flow` 2、`field_moves` 3、`const_static_repair` 5；**诊断码 102**；内建名 32（BI-09 函数名 `user_slice_addr` + `user_read_bytes_checked`/`user_write_bytes_checked`）。
- 下一门 = 1637 + R15 增量。
- 发布：dev-latest 一致于 `0ef5329`（R13 收口，`08:07:00Z`）；R14 `4c80ce4`/`784c3c9` 推送后 release pending（CI/release 异步）→ 下轮核。

## 5. 下一步

① 每轮先探门状态（D91）：门中只读待命；② 非门窗口：核 R15+ 进展/收口、发布终态、待修新增；有新待修/真 bug/回归即修；③ 补记索引/验收/状态块；持续到额度 320（462 轮）用尽。
