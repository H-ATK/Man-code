# 待修专项第 440–443 轮（D91 门中只读待命 + R12 发布终态 + R13 收口核对；无新代码）（2026-12-20）

> 修复 AI 新窗口（423–462）第 18–21 轮；项目 **298–301/320**；goal 轮次头 18–21/40。
> 无源码/测试变更 → 修复 AI 计数不变；**R13 收口带来 `user_overlap_addr` +2** → 当前 **1635**。
> **D91 合规**：440 轮开头非门窗口做只读探针（未跑 cargo）；441–442 主线 R13 门期间（`LOCK: mainline R13 门中 15:36` + cargo/qemu）**只读待命**：未跑 Cargo、未提交、未改共享文件；443 轮门结束/锁释放（非门窗口）补记并提交本窗口观察。

## 1. D91 合规与探针（440 轮，只读）

- 440 开头非门窗口：`lanc env --json` 合法 JSON（10 键：schema/host/target/version/commit/llvm/home/std/pkgCache/targets）；`lanc --check --diag-format json` 合法 JSON 行；`lanc doc --format json` exit 2（格式不支持=用法错误，非缺陷）；**无缺陷**。
- 441–442 主线 R13 门中（R13 = GAP-07 第七刀：`user_slice_addr` + copy 重叠检测 + 32 位目标上限；P0/借用/codegen 轮 → 全量门 + 完整 conformance ~12–13min，实际 714.4s）；修复 AI 只读待命，未触碰 R13 WIP（`l-borrow/*`、`l-hir/*`、`l-mir/*`、`l-codegen-llvm/emit.rs`、新 `user_overlap_addr.rs`、`gap-07-...md`、`KNOWN_PITFALLS`/设计文档等）；门中标记（待修 + 锁 owner）由主线加/撤。

## 2. R12 发布终态（已确认）

- `c3bc048`（R12 收口）**success**（07:43:14）→ **dev-latest 一致于 `c3bc048`**（`07:43:07Z`：SHA256SUMS 07:43:07、win 07:43:03、linux 07:37:51）；`73a93da`/`44b338f`/`c998360` 亦 success；`ae2649b`/`ec60c7d` cancelled。
- 发布链已到 R12 收口（含修复 AI 423–432、R11、R12）。

## 3. R13 收口（只读核对；主线文件未触碰）

- **R13 `ebe71b7`**（20 文件 +583/−30）+ 收口 `0ef5329`：**GAP-07 第七刀/GL-04d——`user_slice_addr` + `user_copy_in/out`（含 checked）重叠检测 + 目标位宽感知 USER 上限**（32 位 2^31 / 64 位 2^47；user↔kernel 区域相交 → -1 不触碰；非 checked 0；紧邻不重叠照常；len=0/esz=0 直通；`@__man_user_copy`、R2 读写 helper、`cap_from_mmio`/cap 访问统一）；**诊断码仍 102**；内建名仍 32 行（BI-09 新增 `user_slice_addr` 函数名）；新 `crates/lanc/tests/user_overlap_addr.rs` **2 项**（定向 2/2，5.01s）。
- **precheck 1**（15:35:51–15:41:33，≈342s）：67 行 / **932 passed** / 0 failed / 1 ignored（`user_overlap_addr` 2、`array_init` 2、`checks` 383/1 ignored、`cli` 64、`test_cmd` 26、`replace_swap` 2、`partial_init` 2、`init_flow` 2、`field_moves` 3、`const_static_repair` 5）；musl/crates/bin 68/lanc/clippy/fmt 全 0。
- **官方门尝试 1 通过**（15:41:33–15:53:27，≈714.4s；开跑 `bf181cf`（434–439 观察 + R12 收口；树含 R13 未提交改动；门中修复 AI 只读 → 窗内无提交）+R13）：**exit 0 / 1635 passed / 0 failed / 6 ignored / 134 行 / 714.4s / QUALITY GATE PASSED / 门后孤儿 0**；`checks` 383/1 ignored、`cli` 64、`bin` 68、`dap` 107、`lsp` 8、`fmt` 7、`test_cmd` 26、`conformance` 15（完整）、`array_init` 2、`user_overlap_addr` 2、`replace_swap` 2、`partial_init` 2、`init_flow` 2、`field_moves` 3、`const_static_repair` 5；QEMU boot smoke + H1 fuzz；fmt/clippy 0、musl 过。
- P-51：窗内无提交（D91 门中）→ 无需 P-51 复跑；**最终 1635 = 门 1635 + 0**；**D91 实测：precheck 1 + 门 1，无重试/无并发 flake**（连续 R12/R13 两轮 D91 各 1 次过）；**R1–R13 完成，下一轮 R14/40**。
- R13 边界（主线，如实）：仍无页表/映射/权限/硬件 EFAULT/故障处理（算术合法坏地址仍 UB）；重叠只覆盖 `user_copy_in/out` 的 user↔kernel 区域（单元素 out 同址良性不判）；32 位只做 IR 常量核验（未在 32 位 QEMU 跑用户内存读写）；32 位 usize 返回宽度沿用 `user_ptr_addr` 约定；`cap_from_mmio` 32 位默认上界 2^31 属预期；未做字节级/批量新 API、validate/页表/CR3/TOCTOU/DMA/`cap_revoke_all(domain)`、跨包域/syscall 边界；不实现 FnMut/FnOnce、Box 字段、for 借用、循环携带初始化、线程/锁/SMP/litmus、OQ-U-07/08/09（D90：全部 1.0 必做）；**GAP-07 仍 🟡**；**Gate-L 未过、无发布**；诊断码 102。

## 4. 待修清单核对（15:55）

- R13 收口**未新增待修**（`git diff bf181cf..0ef5329 -- 待修清单` 为空）；§3.2 可独立项仍归零（DAP 余项=GAP-24/主线；临时目录余项=非 Win/Linux 平台/既有语义；§18.8 外部；UEFI/性能门主线；签名 1.0 不做）。
- 440–442 门中只读、未提交；443 非门窗口补记：本证据、索引（440–443 行）、验收 §0.4（15:56 复核）、待修状态块（443=301/320；当前 1635；R13 收口；R14 待命）。

## 5. 计数 / 发布（15:55）

- **当前 1635**（R13 收口口径 = 门 1635 + 0；修复 AI 423–432 贡献 +13、R11 conformance +1、R12 `array_init` +2、R13 `user_overlap_addr` +2）。
- 组件：`checks` 383（1 ignored；384 总）、`cli` 64、`bin` 68、`dap` 107、`conformance` 15、`array_init` 2、`user_overlap_addr` 2、`lsp` 8、`fmt` 7、`test_cmd` 26、`l-frontend` 67、`replace_swap` 2、`partial_init` 2、`init_flow` 2、`field_moves` 3、`const_static_repair` 5；**诊断码 102**；内建名 32（BI-09 函数名 `user_slice_addr`）。
- 下一门 = 1635 + R14 增量。
- 发布：dev-latest 一致于 `c3bc048`（R12 收口，`07:43:07Z`）；R13 `ebe71b7`/`0ef5329` 推送后 release pending（CI/release 异步）→ 下轮核。

## 6. 下一步

① 每轮先探门状态（D91）：门中只读待命；② 非门窗口：核 R14+ 进展/收口、发布终态、待修新增；有新待修/真 bug/回归即修；③ 补记索引/验收/状态块；持续到额度 320 用尽。
