# 待修专项第 379 轮：`pkg lock`/`pkg verify` 路径依赖端到端 + 确定性 + 漂移/删依赖/缺路径（`checks` 371→372）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 379 轮 = 项目 **237/240**（窗口 38/40）。
> 来源：待修 §3.2 打包/验收——此前只有 `pkg.rs` 单测（解析/渲染/环）与 366 的无依赖 D12 端到端；**「app → liba → libb 两级 path 依赖 → `pkg lock` 列出 2 条且排序 → 再次 lock 逐字节相同 → verify 0 → 改 libb 版本 verify 1 `E-PKG-LOCK` → 重 lock 后 verify 0 → 删依赖 verify 1 → relock 0 条 → verify 0」整条链未端到端**；缺依赖路径错误也未覆盖。
> 范围：`crates/lanc/tests/checks.rs`（+1 端到端，+138）；不改产品代码；提交 `4400075`（基于 `21a03d1`）。

## 1. 新增端到端（`checks` 371→**372**）

`lanc_pkg_lock_verify_with_path_deps_end_to_end`（临时树 `app`/`liba`/`libb`，各含 `mans.toml`+`src/main.man`；`app`→`liba`→`libb`）：
1. `pkg lock` exit 0「已写…2 个依赖」；`mans.lock` 含确定性契约头、`liba` 0.2.0/`path+../liba`、`libb` 0.3.0/`path+../libb`，且 **liba 在 libb 前**（按名排序）；
2. **再次 `pkg lock` 逐字节相同**（确定性）；
3. `pkg verify` → 0；
4. 改 `libb` 0.3.0→0.3.1：`pkg verify` exit 1 + `E-PKG-LOCK` +「不一致」+「重跑 `pkg lock`」；重 lock → verify 0 且锁含 0.3.1；
5. 删 app 的依赖：`pkg verify` exit 1（锁里仍有 2 条）；relock「0 个依赖」→ verify 0；
6. 依赖路径不存在：`pkg lock` exit 1 + `E-PKG-MANIFEST` +「读不到 …mans.toml」。

## 2. 验证（快照 `C:\tmp\man-origin-379` = `21a03d1`+1 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- 当前代码 **PASS（1.38s）** → 本轮**纯补覆盖、无产品代码改动、不声称 FAILED**（既有行为正确；本轮锁端到端契约）。
- `checks pkg` 定向 1/1（0.13s）；`cli` 36/36（5.06s）；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 落盘 `4400075`（`tests/checks.rs` +138；仅 own 1 文件；base=`21a03d1`）。

## 3. 主线 / 发布（10:52 认证查询）

- **主线 R6 已落/收口**（`27ffe06`+`618f8ce`+`68b5866`；官方门 1559 passed / 0 failed / 6 ignored / 555.2s；最终 1566）；**R7 WIP 已开始（未提交、无锁）**：`crates/l-borrow/src/move_check.rs`、`crates/l-frontend/src/diag.rs`、`crates/l-hir/src/check.rs`、`crates/l-mir/src/lower.rs`、`docs/l2/diagnostics.md`（**未触碰**；可能新增诊断码——下轮核）。
- **dev-latest 一致**（`02:49:47Z`；`SHA256SUMS` 02:49:47、win 02:49:44、linux 02:45:48）= `843ca8d`（374 测试）release success；`d665a32`（378 docs）release `50572141831` **in_progress**；`4400075` 将触发；`b245b9a`/`17ed65a`/`b9a4158` release cancelled；`0107cd8` success；362/363/364a failure（历史=359 回归）→ 下轮核终态。
- **计数**：**当前 1566**（R6 最终）；379 `checks` +1 → **下一门预期 1567**（=1566+1；R7 另计）；`dap` **102**、`cli` **36**、`lsp` **6**、`fmt` **7**、`checks` **372/1 ignored**、`ref_container_borrow` **2**、`closure_owned_capture` **3**、`test_cmd` 24、bin 63、`enum_drop` **3**、audit_cap 2、`user_rw_checked` 2；**诊断码 101**。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）；完成度约 60–65%（D90 主线口径）。
- 下一步（380）：核 `d665a32`/`4400075` release / dev-latest 终态与 **R7 动向**（是否新诊断码/门）；取锁回填 379+380；继续待修；剩 2 轮（380–381）为窗口/目标收尾做准备。
