# B14-R15（B14 第十五轮；CI 红修复）——B14-R10–R14 Windows job step 13 失败：BI 单源漂移（新增内置类型 `SpinLock`/`Once` 未同步 03→18 §7 + JSON）；`contract-bi.ps1 -Sync` 修复；contract-all/contract-bi/manual-verify/manual-tutorial-check 本地全 PASS；R10–R14 失败保留；B14 15/40——2026-12-28

> **状态（B14-R15，2026-12-29 00:3x）**：**B14 第十五轮**（D413 连续制）；**B14 非 B13/B12/B11/B10/B9**；**B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；R9–R11、R14 已落部分；spin_lock 读+release 已通；`*g=` 写/SL-3/SL-6/call_once/once_get 未做）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 问题（CI 红，如实回填）
- **B14-R10 `32f2d220`、R11 `c462c129`、R12 `f2b9f61d`（及 R14 `503439bd` 预计同因）Windows job `test (windows-latest)` 在 step 13「Docs contracts + manual examples (GL-05/07)」失败（exit 1）**；其余 3 job（linux-full/ubuntu/arm）成功；**非测试失败/非代码回归**。
- **根因（本地复现）**：`scripts\contract-bi.ps1 -CheckOnly` → **FAIL**：
  - `[WARN] source_only_types: source builtin types not in 03 BI table: Once, SpinLock`（R9 新增内置类型，未入 03 BI 概念表）；
  - `[FAIL] bi_single_source_block_drift`（18 §7 生成块与 03 §5-derived 块不一致；sha 变）；
  - `[FAIL] bi_single_source_json_drift`（`docs\l9.5\gl-07-bi-index-2026-12-27.json` 与 03 §5 派生的 JSON 不一致）；
  - 原因：R9/R10 新增 `SpinLock`/`Once`（类型）与 `spin_new`/`once_new`/`spin_lock`（内置函数）后，**source 派生 BI 索引变化**，但 03→18 §7/JSON 生成物未同步。`contract-all.ps1 -CheckOnly` 仍 PASS（fail=0 warn=1 info=5）；manual-verify/manual-tutorial-check 本地 PASS → step 13 只因 contract-bi 退出 1 失败。
- **修复**：`scripts\contract-bi.ps1 -Sync` → 重写 **18 §7 BI-INDEX block**（`sha256=06792994cb063ec4b18d30b2eacdd6fc2fcfea4561556e7da56bac69d549be51`）+ `docs\l9.5\gl-07-bi-index-2026-12-27.json`；`contract-bi.ps1 -CheckOnly` 现 **RESULT: 0 fail, 1 warn, 2 info → PASS**（WARN 仍为 `source_only_types: Once, SpinLock`——03 BI 32 条概念表未纳入这两个新类型；仅 warn；建议 docs-delivery/Lead 后续在 03 §5 增列）。
- **本地四步全验**：`contract-all.ps1 -CheckOnly` → PASS（fail=0 warn=1 info=5）；`contract-bi.ps1 -CheckOnly` → PASS（0 fail/1 warn/2 info；block_sha256=06792994…）；`manual-verify.ps1` → **34 passed, 0 failed → PASS**；`manual-tutorial-check.ps1` → **PASS**（all complete blocks type-check）。四步退出码均 0。
- **改动文件**：`设计文档/18-附录：诊断码、属性、关键字、CLI总表.md`（§7 BI-INDEX 块）、`docs/l9.5/gl-07-bi-index-2026-12-27.json`；**未改 03**（`-Sync` 只写 18+JSON；03 为源）；无 Rust 源码/测试改动（tests 1974 不变；evidence 129/1978/6/1972/1974 不变）。
- **CI 记录（不隐瞒）**：**R10 `32f2d220`、R11 `c462c129`、R12 `f2b9f61d` → Windows job failure（step 13；BI 漂移），保留**；R9 `6744b442` 4/4 success；R14 `503439bd` queued（同因预计 failure，留待回填）；R13 `b2c29972` in_progress（同因预计 failure）。**修复随 R15 推送；因需 CI 验证 Windows step 13，本轮不加 `[skip ci]`**（docs/BI 修复 → 触发 1 次 CI；public 免费；D367 无付费）；R15 若 4/4 success → 证明修复生效；**R10–R14 旧 run 不追溯为 success**（保留失败记录）。
- **教训**：新增内置类型/构造器（`SpinLock`/`Once`/`spin_new`/`once_new`/`spin_lock`）不仅改代码，还会改 **BI single-source**（03 §5 → 18 §7 + JSON）——每轮 code 改内置 API 后必须跑 `contract-bi.ps1 -CheckOnly`（或 `-Sync`）＋ docs 四步；后续 M1（call_once/once_get 等）同。

## 2. 边界（诚实）
- 本轮为 **CI 修复/文档同步轮**（非新功能）：无 Rust 源码/测试改动；M1 状态不变（R14 的 spin_lock 读+release；写/SL-3/SL-6/call_once/once_get 仍未做；不关闭 GL-04c；不称安全）。
- IR-83 OPEN；矩阵 129 行；borrow 179；R-12 11/11（sha `AADCC60594F1B8FA` 沿用）；tests 1974；evidence OK（129/1978/6/1972/1974）。
- 锁/全量门：`ai-write.lock` 仍 busy（Lead 并行 verify 占锁）→ **全量门未跑；B14 不称 clean**。
- 不预判 v57；不发布/P0 不 waiver/L2；Gate-L NOT_PASSED；1.0 未完成；D398 待用户。

## 3. 下一步（B14-R16+）
- 查 R15 CI（Windows step 13 应绿；4/4）；回填 CI 状态（R10–R14 失败保留/原因/修复 commit）；若仍红 → 继续查（`contract-all`/manual-verify/manual-tutorial-check Windows 细节）。
- 回 M1：`*g = v` 写 + SL-3 guard 内禁调用/分配/嵌套/CS + SL-6 静态重入；`call_once`/`once_get`；每改内置 API 后跑 `contract-bi`；锁窗口全量门；CI 回填。
- 建议 Lead/docs：03 §5 概念表补 `SpinLock`/`Once`（消除 source_only_types warn）；决定是否将本次 Windows 红/修复记入 D 记录。
