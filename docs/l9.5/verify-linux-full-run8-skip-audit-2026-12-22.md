# Linux full 第 7/8 跑 Skip/count 审计（verify-release；2026-12-22 20:1x；**观察期未退出/IR-15 仍 OPEN**）

> 角色：并行 AI-2 `verify-release`（task-14 续）。Lead：主线 B4-R6 收口 `f32dc2ca`——Linux full 第 7 跑 `51049235501`（`a7ae78bf`）**首绿**；ci 四 job + release success；观察期未退/B4-R7；**skip/count 审计未做**；候选 C 须 >`a7ae78bf` 且含 `f32dc2ca`（IR-19）；dev-latest 仍非一致集；F-05 挂接=头号卡点；F-01 保持 OPEN；等第 8 跑；不重下资产；不改 CI/核心；不写通过。
> 本文件：**用公开 API/check-run 注解/步骤结论/源码对第 7/8 跑做只读 skip/count 审计**（**无 gh/token**；artifact/job 日志匿名不可读：artifact zip **401**、job logs **403 "Must have admin rights"**；不下载日志、不伪造日志内容）。证据快照：`verify-linux-full-run{7,8}-{jobs,checkruns}-snapshot-2026-12-22.json`、`run8-annotations`、`run8-windows-annotations`、`run8-ci-run`、`verify-f03-devlatest-release-api-snapshot-2026-12-22-{2006,2014}.json`、`-release-runs-snapshot-...-2014.json`。

## 1. 第 7/8 跑事实（公开 API；2026-12-22 20:0x–20:1x 核对）

| 跑 | run id | head | linux-full 观察 job | ci 四 job | 结论 |
|---|---|---|---|---|---|
| 第 7 跑（首绿） | `51049235501` | `a7ae78bf` | `linux-full (ubuntu; observing v1)` **completed/success**；11:46:23Z–11:54:04Z（≈461s）；注解 1 条=Node warning | arm/ubuntu/windows/linux-full 全 success（windows 11:46:17Z–11:57:45Z） | ci run **completed/success**；release `51049235290` success（12:02:16Z） |
| 第 8 跑（含 Skip/count audit 注解） | `51052629058` | `f32dc2ca` | `linux-full (ubuntu; observing v1)` **completed/success**；12:03:49Z–12:10:39Z（≈410s）；步骤 1–12 全 success：Preflight → `--no-run` → `cargo test --workspace` → **Ignored gate tests（QEMU 全局地址串行 + H1 120 串行）** → **Skip/count audit** → Upload；注解 2 条=Node warning + **AUDIT notice** | arm 12:03:48–12:04:29、ubuntu 12:03:50–12:04:23、windows 12:03:45–（success；注解 Node + `doctor: 0 errors, 0 warnings`）全 success | ci run **completed/success**（12:14:04Z） |

- **8 跑 Skip/count audit 注解（原文）**：`LINUX-FULL AUDIT: passed=1636 failed=0 ignored=6 rows=144 failed_lines=0 skip_lines=0`；**另无 `SKIP:` 注解**；**无 `lld-link not found` / `OVMF firmware not found` 告警**（→ UEFI PE-link / OVMF 测试未自跳过，应实跑；`tier2_*` 工具在位）。
- 预期跳过清单（`linux-full-ci-job` §观察期退出条件）：`host_debug_executable_build_is_reproducible` 非 Windows 跳过 1（**early-return + `eprintln!("跳过…")`，cargo 捕获 passing 输出 → 日志内不可见**）；`tier2_uefi_pe_link`/`tier2_uefi_boots_in_ovmf` 工具/OVMF 命中应实跑（本跑无缺失告警 → 实跑）；DAP 107 为 `#![cfg(windows)]` **排除非跳过**；A-04 PE 1 项 Windows-only 排除。

## 2. 计数对账（Linux 工作区 vs Windows oracle）

- Windows oracle（同 `a7ae78bf`，R6 本机全量门 19:46:42–20:02:17，935s）：**1749 passed / 0 failed / 6 ignored / 146 行**。`check.ps1`：Step `cargo test`（`cargo test --quiet`，工作区）+ 2 个 ignored 复跑行（L67 `checks global_address_is_valid_at_runtime --ignored`、L71 `fuzz_h1_structural_smoke --ignored`）→ **146 行 = 144 工作区行 + 2 ignored-run 行**；工作区 1749−2 = **1747 passed / 6 ignored / 144 行**。
- Linux 第 8 跑工作区（audit notice）：**1636 passed / 0 failed / 6 ignored / 144 行**；Ignored gate tests 步骤单独 PASS（QEMU 全局地址 + H1 120；**不计入 audit notice**，与 Windows 2 个 ignored-run 行对应）。
- **差异对账**：1747 − 1636 = **111** = **107**（`crates/lanc/tests/dap.rs` `#![cfg(windows)]`；107 个 `#[test]`；Linux 上该测试目标仍编译/运行但 0 tests → **行数仍 1**）+ **4**（`crates/lanc/tests/checks.rs` 的 `#[cfg(windows)]` 测试：`dap_shows_scalar_locals_and_params_at_breakpoint`、`link_section_survives_host_pe`、`doctor_d16_accepts_backslash_manifest_paths`、`doctor_d16_accepts_case_variant_manifest_paths`）→ **111 ✓**；行数 144=144 ✓；ignored 6=6 ✓；failed 0=0 ✓。
- **跳过审计**：`skip_lines=0`（无 `跳过` 行）、无 `SKIP:` 注解、`failed_lines=0`、ignored=6 与 Windows 一致 → **无未解释的跳过/失败/计数差额**；早退跳过（`host_debug…` 1）与 UEFI 实跑/排除（DAP 107、A-04 1）如上。**结论：count/skip 对账通过（基于 notice/注解/步骤/源码；非日志逐行）**。
- **与主线口径对账**：主线 B4-R7 `404c0fe9` 记「差额 113=DAP 107+6 Windows 条件；无异常」；本线细化：Windows gate 1749 = 工作区 1747 + 2 ignored 复跑行（check.ps1 L67/L71）→ 1747−1636 = **111=107+4**（4=checks.rs cfg(windows) 测试），余 2 = ignored 复跑行（Linux 在单独步骤执行）；**两种拆法数值一致、结论一致（无异常）**。

## 3. 观察期退出清单（`linux-full-ci-job` §观察期退出条件）

| 条件 | 状态（本线核对，20:1x） |
|---|---|
| ① 连续 ≥2 次 `linux-full` 绿 | **✓ 已满足**：第 7 跑 `51049235501`（`a7ae78bf`）+ 第 8 跑 `51052629058`（`f32dc2ca`）观察 job 均 success；其间 `ci` run `51050338478`（`56cf527a` docs-only）亦 success |
| ② Skip/count audit 注解核对（passed/failed/ignored/行数；`跳过` 仅 expected） | **✓ 本审计完成**（§2：1636/0/6/144；failed_lines=0；skip_lines=0；111=107+4；ignored 6=6；UEFI 无缺失告警；ignored gate tests PASS） |
| ③ 日志/artifact 归档 | **✗ 本线未取得**：`linux-full-logs` artifact（29,827 B，id `17544582020`）匿名下载 **401**；job logs **403**；需 **Lead/主线 token 归档**（或 GitHub 登录导出）；本审计未读日志原文 |
| ④ Lead/独立评审核对 + 移除 `continue-on-error` + 计 L-01/M-03/IR-05 | **主线 B4-R7 `404c0fe9` 已提交观察期退出**：移除 `continue-on-error`、linux-full 转 **blocking** 并更名 `linux-full (ubuntu; full workspace v1)`；计 GAP-25 Linux 宿主全量子项（不关 GAP-25 整体）；**IR-05 主线 RESOLVED 待评审**；**③ 日志/artifact 归档本线未取得**（401/403；需 Lead/主线 token）；④ Lead/independent 评审待；**IR-15/IR-05 关闭归 Lead/independent**；blocking 第 3 绿 `51055034344`（head 404c0fe9）in_progress；**不写“Linux 全量通过”/不计 1.0** |

## 4. 候选/资产现状（IR-19/D107；不重下资产）

- **候选 C 须 >`a7ae78bf` 且含 `f32dc2ca`（IR-19；Lead/independent）**；`8a7c77e5` 预审快照已过时（pre-audit only）。
- dev-latest：`a7ae78bf` release `51049235290` success 后更新（20:06 快照：Linux `596f18d0…`/`16d0475a…`/`80432b9d…`、full `c16bbe2a…`、Inno `14a0f63f…`、portable 仍旧 `baee3aba…`、`SHA256SUMS` `77636b27…`、`SHA256SUMS-linux` `3f2891af…`、无 provenance）；**20:14:48Z 又在变动**（assets=5：Linux 3 资产被移出/重传中；release run `51053611357` head `35f94e98` in_progress、`51054349749` head `7f994150` pending）→ **仍非一致集、候选 C 未冻结**；**按 Lead 不重下资产**；**F-05/CI 挂 portable+provenance 一致重发=头号卡点（主线/Lead）**；**F-01 保持 `FIXED_AWAITING_REVIEW`/OPEN**；**F-04 待一致集**。

## 5. 边界/限制

- 本审计**只读**：公开 GitHub API（anonymous）+ 源码 + 文档；**未下载** artifact/日志（401/403）、未下载资产、未跑 cargo/构建/全量门、未改 CI/核心/共享/他线 WIP；未替 Lead/independent 宣告观察期退出/IR-15 关闭/L-01/GAP-25/1.0；不写通过。
- 限制：ignored 6 个测试**名单**、`host_debug…` early-return 跳过行、`tier2_*` 实际运行输出**未从日志逐行核对**（需 artifact/token）；step 结论 + notice + 无缺失告警 + 源码对账为间接证据；`linux-full-logs`（29,827B）待归档。
- 关联：`docs/l9.5/linux-full-ci-job-2026-12-22.md`（退出条件/第 7 跑）、`mainline-40-rounds-2026-12-22-b4.md`、`verify-linux-full-run4-2026-12-22.md` §7、`parallel-verify-requests-p5-2026-12-22.md` §10、`verify-evidence-package-index-2026-12-22.md` §5.8、`verify-release-readiness-2026-12-22-p10.json`、`independent-review-*`（IR-19）、`HANDOFF.md`。
