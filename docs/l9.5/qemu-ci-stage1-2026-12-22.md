# QEMU CI Stage 1（GL-05）+ B4-R3..R8 CI 实跑回填（B4-R9，2026-12-22 晚）

> 性质：**CI/证据轮**（非 P0；用户 18:50 恢复后第 4 轮）。两件事：① 落地 docs-delivery 提案 `ci-qemu-examples-proposal-2026-12-22.md` §10 的 **QEMU CI 阶段 1（观察）**（Lead 2026-12-22 原则批准；owner 主线）；② 回填 B4 R3–R8 各提交的 GitHub Actions `ci`/`release` 实跑结果（R3 起 R-06 CI 接入、R4 Linux full 接入后的实跑），并记录本轮一个被回退的 GAP-25 负结果（见 `KNOWN_PITFALLS.md` P-137）。
> 改动：仅 `.github/workflows/ci.yml`（Windows job 加 2 step：QEMU 观察步 + artifact 上传）；**无 crates/scripts/Cargo 改动**；Windows 测试数 1749 不变；未跑本机全量门（无代码/门脚本改动；本地 `manual-qemu-verify` 8/8 已验）。

## 1. QEMU CI Stage 1（观察）——`ci.yml` Windows job

- 插入位置：`Build lanc`（`cargo build -p lanc`，生成 `target\debug\lanc.exe`）之后、`Portable package (Windows)` 之前；`if: runner.os == 'Windows'`。
- 步骤（按提案 §10 阶段 1）：
  1. `Manual QEMU examples + lanc new flow (GL-05) [observe]`：`continue-on-error: true`（**观察期**：失败可见但不阻塞 job）；`shell: pwsh`；运行
     `powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-qemu-verify.ps1 -FailOnBlocked -OutDir docs\l9.5 -Label gl-05-qemu-verify-2026-12-22`
     （`-FailOnBlocked`：缺 QEMU/lanc 时 step 失败，**不允许静默跳过**）。
  2. `Upload QEMU examples evidence artifact`：`actions/upload-artifact@v4`，`name: gl-05-qemu-verify`，`path: docs/l9.5/gl-05-qemu-verify-2026-12-22.json`，`if-no-files-found: warn`。
- 本机验证（R9，Windows；同脚本同参数，输出到 `%TEMP%\b4r9_qemu\b4r9-local.json` 以免改动 docs-delivery 证据文件）：**total=8 passed=8 failed=0 blocked=0 new_flow=PASS**，wall **52s**；8 例：`uart`(boot-image, BLM) / `asm`(BLASM) / `cap_mmio`(BLBV) / `interrupt`(BLSOD) / `timer_irq`(BLSACNRD) / `nested_irq`(BLIOD) / `user_uart`(BLGUTPKUTPK) / `new_flow`(new+build, BLM)，均 `alive=True`。
- YAML 校验：`yaml.safe_load(ci.yml)` 通过；Windows job steps 顺序含 `LLVM 23.1.7 + QEMU (Windows test oracle)` → … → `Build lanc` → `Manual QEMU examples … [observe]` → `Upload QEMU examples evidence artifact` → `Portable package (Windows)`。
- **CI 实跑（观察轮，已回填）**：run **`51066915785`**（head `3b28db3e`，R9 提交；2026-12-22 21:15 触发）：`ci` **completed/success**（四 job 全 success：windows / ubuntu / ubuntu-24.04-arm / linux-full）；Windows job 步骤 **`Manual QEMU examples + lanc new flow (GL-05) [observe]` → completed/success**；**`Upload QEMU examples evidence artifact` → completed/success**；run artifacts 含 **`gl-05-qemu-verify`（1,841 B）** + `linux-full-logs`（29,813 B）+ `conformance-report-windows`；无 failure 注解。→ **观察轮绿**。（本机 8/8 + 52s 见上；CI 侧 8/8 以 step success + artifact 为准——artifact 内容需登录下载，本轮未匿名读。）
- **Stage 2 就绪**：观察轮已绿（1 轮）；下一轮（B4-R11）可去掉 `continue-on-error`（blocking）并把同一调用加进 `scripts/check.ps1`（与 CI 同脚本；本地门将 +~60s）；本轮**未做 Stage 2**（按用户“本轮结束后先暂停”）。
- **Stage 2（下一轮/一轮绿后；本文件只记录计划，未做）**：去掉 `continue-on-error`（blocking）+ 把同一调用加进 `scripts/check.ps1`（`Step 'manual QEMU examples + lanc new flow (GL-05)'`，置于 docs contracts Step 之后、QEMU boot smoke 之前；与 CI 同脚本）；观察判据 = step success + artifact `summary.passed=8, failed=0, new_flow=PASS`；回滚 = 删 `ci.yml` 两 step（+ check.ps1 Step）；详见提案 §10。
- **与 `linux-full` 的 QEMU 覆盖关系（避免混淆）**：`linux-full`（blocking）已含 QEMU 测试（`cargo test --workspace` 内 `checks.rs` 的 QEMU 目标机/引导测试 + ignored 步 `global_address_is_valid_at_runtime` + H1 120）；本 Stage 1 是 **docs/manual/examples/qemu 的 8 个示例文档代码**在 QEMU 目标机的逐例运行（GL-05 证据），两者互补、不重复同一断言集。Linux 上跑同一 `manual-qemu-verify.ps1`（需 `pwsh`+QEMU+OVMF）列为第二批（提案 §10；本轮未做）。
- **边界**：8/8 是 **QEMU x86_64 目标机**（非真机/非物理 UEFI）；不宣称 GL-05 关闭/Gen-L 通过；QEMU 示例 8/8 不覆盖 GL-06 dogfood 全部项。

## 2. B4 R3–R8 CI 实跑回填（2026-12-22 晚核对；GitHub Actions）

| 轮 | commit | `ci` run | `release` run | 备注 |
|---|---|---|---|---|
| R3 | `66f84b78` | —（随下一提交触发） | — | R-06 接入代码提交；实际 run 落在 `e7249d7e`/`45c11e59` |
| R3 | `e7249d7e` | #50987252600 success | — | 含 R-06 docs Step（contract-all/manual-verify/manual-tutorial） |
| R3 | `45c11e59` | #50987290343 success | — | R3 证据回填 |
| R4 | `afd2f32f` | #51025163299 success（**workflow 绿但 linux-full job 失败**：preflight 缺 riscv qemu；观察期 continue-on-error） | #51025163306 success | R4 Linux full v1 接入 + A-02..A-06 |
| R4 | `d78d3c94` | #51027014642 success（linux-full job 失败：cargo test exit 101；观察期） | — | preflight 修复 |
| R5 | `efe1b0f0` | #51029383477 success（linux-full job 失败 exit 101；观察期） | — | 失败注解 |
| R5 | `027fb10f` | #51032512611 success（linux-full job 失败 exit 101；观察期） | — | TAIL 注解 + 暂停收口 |
| R6 | `8a7c77e5` | #51047261782 success（linux-full job 失败：3 项 Linux 专属；观察期） | #51047261667 success | find_tool_tests 修复 + 注解升级 |
| R6 | `a7ae78bf` | #51049235501 success（**四 job 全 success**） | #51049235290 success | **Linux full 首绿**（第 7 跑） |
| R6 | `f32dc2ca` | #51052629058 success（四 job 全 success） | — | 第 8 跑 + Skip/count audit |
| R7 | `404c0fe9` | #51055034344 success（**linux-full blocking 首绿**） | — | 转 blocking（第 3 绿） |
| R7 | `34ce4f98` | #51056742890 success | — | R7 回填（docs） |
| R8 | `9f5383d7` | #51061195876 success | — | M-01 证据刷新（docs/evidence） |
| R8 | `0e955da6` | #51063478757 success | — | H2 回填（docs） |

- 说明：R4–R6 的 `ci` workflow 结论为 success 是**观察期**语义（linux-full `continue-on-error: true`；job 自身 failure 已在证据/台账逐跑记录）；R7 起 `linux-full` blocking，workflow success 即四 job 全绿。release workflow 仅在含发布相关改动的提交上触发（afd2f32f / 8a7c77e5 / a7ae78bf），均 success。
- 缺口：`66f84b78` 无独立 run（中间提交）；release 仅在部分提交触发（正常）；无 failed workflow 需处理。

## 3. 本轮负结果（未合入；仅记录，防重做）——GAP-25 检查算术「值 + 溢出位」IR 融合

- 想法：codegen 把 `t = add/sub/mul(l,r)` + 紧跟 `flag = overflow_flag(op,l,r)` 融合成单条 `@llvm.{s,u}{add,sub,mul}.with.overflow`（旧 IR 每处 checked 算术 2 次算术 + 重复 load 操作数；融合后 1 次 + 1 次 load）。
- 实测（base=`HEAD` `emit.rs`；cand=融合；同机交替）：IR 文本 **16.37MB → 15.45MB（−5.6%）**、`load` **100,009 → 80,007（−20%）**（每个 checked 算术多 2 次 repeat load 被省）；但 **readall40k `-O2` 编译** base 18.66/18.38/18.55s vs cand 18.92/18.56/19.68s（无收益、略慢）；`-O0` 编译 3.73–4.03s vs 3.73–3.99s（无差异）；30M 次 checked-add 循环运行 `-O2` 15–17ms vs 14–15ms、`-O0` 85–88ms vs 86–87ms（无差异）；`real-bench` 交替 2 轮噪声大（median_c_over_man base 0.906/0.832 vs cand 0.881/0.867，单 workload 波动 ±20%，不能归因融合）。
- 结论：**LLVM 在 -O2/-O0 已把重复的 `add` 与 `sadd.with.overflow` 合并（DAG CSE），融合只减小 IR 文本，不带来可测的编译/运行收益**；按 D91（质量不降提速）**回退**，不保留 160 行复杂度。负结果记入 P-137；`emit.rs` 已恢复 HEAD（`git diff crates/` 为空）。
- 教训：做 codegen 微优化前先在目标 pass/优化级验证 LLVM 是否已 CSE；对「读多写少/算术」微基准要确保未被优化掉（本轮先遇到循环被 LLVM 删除/向量化，需返回依赖值才可测）；噪声大的 bench 需同窗口交替 + 多轮，不据单轮下结论。

## 4. 边界/剩余
- QEMU CI Stage 1 = 观察期（`continue-on-error`）；Stage 2（blocking + `check.ps1` 接入）待观察轮绿后做；Linux 上跑该脚本待第二批。
- 8/8 是 QEMU 目标机示例验证；不改变 GL-05/06/07 未关闭、Gate-L 未过、1.0 未完成。
- CI 回填仅覆盖 B4 R3–R8；更早 B3/其他批次回填见对应台账；release 触发规则未改。
- 并行 AI/修复 AI WIP 未动；本轮仅改 `ci.yml` + 文档/状态。

## 3. Stage 2（blocking；B5-R1，2026-12-22 晚）：QEMU 示例进 CI + 本地门

> 观察轮绿（§1：run `51066915785` / `3b28db3e`：QEMU step success + artifact `gl-05-qemu-verify` 1,841 B；本机 8/8、52s）→ 按提案 §10 阶段 2 转 **blocking**（Lead 原则批准；owner 主线）。

- **`ci.yml`**：`Manual QEMU examples + lanc new flow (GL-05) [observe]` → 去掉 `[observe]` 与 `continue-on-error: true`（**失败即 CI 红**）；artifact 上传 `if-no-files-found: warn` → **`error`**；注释记录 Stage 1 观察轮绿 + Stage 2 blocking + 回滚（删两步即可）；其余不变（`-FailOnBlocked -OutDir docs\l9.5 -Label gl-05-qemu-verify-2026-12-22`）。
- **`scripts/check.ps1`**：新增阻塞 Step（docs contracts Step 之后、QEMU boot smoke 之前；与 CI 同脚本/同参数）：
  `Step 'manual QEMU examples + lanc new flow (GL-05)' { powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'manual-qemu-verify.ps1') -FailOnBlocked }`
  - 默认 `-OutDir docs\l9.5 -Label gl-05-qemu-verify-2026-12-22` → 门运行会**刷新** `docs/l9.5/gl-05-qemu-verify-2026-12-22.json`（证据随门更新；提交时一并带上门跑结果）；`-FailOnBlocked` 缺 QEMU/lanc 即失败（不静默跳过）；本机独立跑 **8/8、51.6s**（+门 ~55–65s）。
- **验证（已回填）**：`check.ps1` 语法解析 0 错；独立 Step 8/8（51.6s）；**全量门（含新 Step）`2026-12-22 22:07:57–22:25:50`（1072.6s ≈17.9min；exit 0；1749 passed / 0 failed / 6 ignored / 146 行；`manual QEMU examples + lanc new flow (GL-05)` → **8/8 PASS**（uart/asm/cap_mmio/interrupt/timer_irq/nested_irq/user_uart/new_flow）；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS：contract-all fail=0 warn=1 info=5、manual-verify 26/26；QEMU boot smoke + H1 120；门后孤儿 0）**；门期间 HEAD 无变化（`f0c1d330`）、crates/scripts/Cargo.* 零改动（除本 WIP `check.ps1`）；**门刷新了 `docs/l9.5/gl-05-qemu-verify-2026-12-22.json`**（`git_head=f0c1d330`、`generated_at=2026-12-22T22:25:29+08:00`、8 例），随本提交入库。**CI blocking 实跑（已回填）**：run **`51082097182`**（head `8e24c6b7`，B5-R1；2026-12-22 22:27 触发）：**completed/success**；四 job 全 success（windows / ubuntu / ubuntu-24.04-arm / linux-full）；Windows job 步骤 **`Manual QEMU examples + lanc new flow (GL-05)` → completed/success**（blocking，无 continue-on-error）；**`Upload QEMU examples evidence artifact` → completed/success**；artifacts：**`gl-05-qemu-verify`（1,841 B）**、`linux-full-logs`（29,808 B）、`conformance-report-windows`（1,620 B）；无 failure 注解。→ **QEMU CI Stage 2 blocking 在 CI 上验证通过**。（Stage 1 观察：run `51066915785`；本机门：22:07:57–22:25:50 / 1749/0/6/146 / QEMU 8/8。）
- **边界**：8/8 = QEMU x86_64 目标机示例（7 示例 + lanc new 流程）；非真机/非物理 UEFI；不宣称 GL-05/06 关闭；Linux 上跑同脚本仍待第二批；`manual-fragments-*` 不进门；回滚 = 删 `ci.yml` 两步 + `check.ps1` Step。
