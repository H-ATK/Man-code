# task-166（最终）：**B13 终稿全量门 PASS — GATE_EXIT=0 / 901s（15m01s）** + **R35 att1 infra failure → 免费 rerun 一次 → att2 success** + R34/R36 CI success；**只作终稿门证据，不追溯 40/40 clean（B13 clean 仍 0/40）**

> 角色：verify-release（task-166；最终；D407）。**不称 clean；不关 Gate/不代签/不称安全；B13 非 B9；无付费。**
> **结论**：①**全量门已跑完并 PASS**：`scripts\check.cmd` 于 **00:09:46→00:24:47**，**GATE_EXIT=0，901s（15m01s）**，`QUALITY GATE PASSED`；lock 已释放（owner.txt 已删；无 cargo/qemu 残留）。②**R35 att1 Windows infra failure 保留**（choco QEMU 404；tests skipped；非代码）；**Lead 决定免费 rerun failed job 一次 → `POST rerun-failed-jobs` 返回 HTTP 201（不是 403）→ att2 completed/success**（windows job `161211535604` success 16:09:41Z→16:30:21Z = 20m40s；另 3 job success）。③**R34 `52133601110` att1 success**；**R36 `52134385792` att1 success**。④**仅终稿最终门证据；不追溯 B13 40/40 clean；B13 clean 仍 0/40**；不预判 clean/v57；不关 Gate；不称安全。

## 1. 全量门（终稿；一次）

- **运行点**：HEAD `265f0e83`（D407；= `5697b1ba` + task-163 verify docs `a42244a1` + D407 docs/state）；**`git diff 5697b1ba HEAD -- crates/ tests/` 为空**（仅 docs/status；当前 HEAD `58d1fc4b` 亦无 crates/tests diff）→ 与终稿 `5697b1ba` 同代码/测试树。
- 命令：`scripts\check.cmd`（先写 `ai-write.lock\owner.txt`；跑完 00:24:53 删除；lock 目录留下空目录，owner 不存在；**无 cargo/qemu 进程**）。
- **结果：`GATE_EXIT=0`；`elapsed_s=901`（15m01s）；日志 27,984B；`QUALITY GATE PASSED`**。
- 步骤全过（无 FAILED 步骤）：
  - cargo fmt --check；cargo clippy；cargo check (linux musl target)；evidence counts (claims vs snapshot)；cargo test；
  - docs contracts + manual examples (GL-05/07)；
  - **contract-all (GL-07)：fail=0 warn=1 info=5 → PASS**（diagnostics 102 codes/28 extras/0 missing、attrs、keywords、cli 均 PASS；**warn=binary_stale**：`lanc` 二进制 mtime 22:31:40 旧于最新 crate 源 23:59:32 —— R9 后仅测试文件改动、bin 未重建；**非契约漂移**；诊断复核 JSON 已存）；
  - **contract-bi (R-04/GL-07)：0 fail / 0 warn / 2 info → PASS**（single-source PASS `block_sha256=f79ac4e1…`；planned=9；32 rows/85 names）；
  - manual-verify；manual-tutorial-check；**manual QEMU examples + lanc new flow：8/8 PASS（new_flow=PASS）**；
  - QEMU boot smoke：1 passed；D66 H1 structural fuzz（120 cases）：1 passed；tools PASS。
- **范围**：**只作终稿最终门证据**；**不追溯/不称 B13 40/40 clean（B13 clean 仍 0/40）**；失败保留（本次无失败；warn 如实）；不预判 v57。

## 2. R35 rerun 与 CI 回填

- **R35 `62b64c5a` run `52133979373`**：
  - **att1 failure（保留）**：windows job `161207173264` **step 6 `LLVM 23.1.7 + QEMU (Windows test oracle)`**：choco 下载 QEMU `qemu-w64-setup-20261218.exe` **404** → `QEMU not found ... after choco install`；**infra failure；tests skipped；非代码回归**；另 3 job success。
  - **rerun（Lead 批准；公开仓免费；$0）**：`POST /repos/H-ATK/Man-code/actions/runs/52133979373/rerun-failed-jobs` → **HTTP 201**（**未遇 403**）；**att2 completed/success**；windows job `161211535604` **success** 16:09:41Z→16:30:21Z（20m40s）；arm/linux-full/ubuntu 3 job success。
- **R34 `1ab156fb` run `52133601110` att1 → completed/success**。
- **R36 `49d3c6a8` run `52134385792` att1 → completed/success**。
- R37–R40 docs-only；R9 att1=P-18 偶发候选保留（不写已确认 flaky）；**不称 clean**（B13 clean 仍 0/40；全量门仅终稿证据）。

## 3. 残余 / 边界

1. 门 contract-all warn=1 `binary_stale`（测试文件 mtime 新于 R9 lanc；非契约漂移；PASS）；未重建/未重跑（门一次；final 证据）；如实保留。
2. 门跑于 `265f0e83`（= `5697b1ba` + docs/state only；crates/tests diff 空）；当前 HEAD 已前进（docs-only）。
3. **B13 clean 0/40 不变**；终稿门不追溯；R37–R40 docs-only 自审/终稿（非 verify/independent）；R35 att1 infra failure 保留；R35 att2 success；无付费。
4. **B13 非 B9**；不称安全；GL-04a/GL-04c 未完成；IR-83 OPEN；GL-07 CLOSED（F1；GL-05/06 0/2）；Gate-L NOT_PASSED；1.0 未完成；D398 glibc 边界待用户；B14 不自动开。
5. 门运行写入 `docs/l9.5/gl-05-qemu-verify-2026-12-22.json`（此前已有未提交改动；verify 未提交该文件）；lock owner 已释放。

## 4. 证据

本报告 + `verify-task-166-b13-final-gate-r35-rerun-2026-12-28.json`；归档 `Man大文件\task-166-b13-final-gate-r35-rerun-2026-12-28\`（`t166-gate.log`、`t166-gate-result.txt`、`t166-diag.{json,md}`、`r35-run-att2.json`、`r35-jobs-att2.json`、SHA256SUMS）。关联：`b13-final-2026-12-27.md`、`mainline-40-rounds-2026-12-27-b13.md`、`verify-task-163-*`。
