# C+3 / E4 gate 证据（verify-release；2026-12-23 18:54–19:1x）：E4 CI 绿、范围可核、本地检查（E4=`9b504a93`）

> 角色：并行 AI-2 `verify-release`（task-14）。依据 **D114/D115/D116/D117**（`docs/l9.5/candidate-c3-decision-2026-12-23.md` §1–§7；19 §4.37–§4.40）。**E4 = C+3 候选/release head = `9b504a935b7b12dfb8260fbba82ce7a59e1523e8d29595639352f2fa1a4263c2`**（`origin/candidate-c3`；父 = E3 `f989ef49`；**不再加 E5**）。
> 口径：**E3 作废**（CI 红；不触发 release/不进 P11）；**E4 CI 必须全绿**（本文件记录绿）；C+3 **未构建/未冻结/未发布/非 release-ready**；C+2 保留缺陷候选；不写 29/29、F-04 全过、C+2/C+3 release-ready、发布；P0 不 waiver；L2。证据：`candidate-c3-e4-gate-2026-12-23.json`。

## 1. E4 身份/范围（可逐项核）

- **E4**：`9b504a935b7b12dfb8260fbba82ce7a59e1523e8d29595639352f2fa1a4263c2`；**E3→E4 仅 `crates/lanc/tests/checks.rs`（+82/−11=93 行）**（来自 B5-R25 `b7ed0596`：`install_sh_installs_and_uninstalls` 夹具 `manifest.files` 真实哈希 + sha256 stub/PATH；test-only）。
- **E2→E4 共 17 文件**：`crates/lanc/tests/checks.rs`、`dist/linux/install.sh`、`dist/linux/install-smoke.sh`、`dist/linux/install-upgrade-smoke.sh`、`docs/l6/repair-485-*`（3）、`docs/l6/repair-index-480-519.md`、`docs/l7/{acceptance-18.8,release-candidate-assets-2026-12-22,release-fault-injection-smoke-linux}.md`、`docs/l9.5/candidate-c3-gate-2026-12-23.md`、`docs/l9.5/evidence-counts.json`、`docs/l9.5/verify-c3-smoke-{install,upgrade}-2026-12-23.txt`、`status/manifest.json`、`规划清单/Man语言-待修清单.md`。
- **允许/禁止核对**：`crates` 仅 `crates/lanc/tests/checks.rs`（测试文件；无产品/编译器/运行时）；**无 `.github/`/CI/workflow**；无 `Cargo.*`、`dist/windows`、`dist/package.ps1`；**无 B5 其他 crates/产品**；C/C+1/C+2 未动。
- **`dist/linux/install.sh`**：sha256 **`38645def84d79e5476d32696fb871fb8a3419ebc6a94e2e71ed9c2cd2fb382a1`**（33,373 B；= E3 = `28cecbb6` = verify 19/19 复测快照；**未变**→无需重冻结/重跑 19/19）；E2 旧 `bd6cdfae…`（20,840 B）。
- **E3 作废**：E3 `f989ef49` CI 红（`install_sh_installs_and_uninstalls`：旧夹具 `manifest.files:[]` 被 repair-485 `install.sh` 拒绝）；**E3 不用于 release/归档/P11**。

## 2. E4 CI（run `51314533415`；**success**）

- **Run**：`51314533415`；`ci`；`event=push`；branch **`candidate-c3`**；head **`9b504a93`**；created `2026-12-23T10:54:36Z`；**completed / success**；**badge `ci - passing`**（branch `candidate-c3`；此前 E3 红时 badge=failing）。
- **Jobs**（run 页/ job 页）：`test (ubuntu-latest)` **success**；`test (ubuntu-24.04-arm)` **success**；`windows-latest` job page `job-status=completed`（run 页 completed/success）；`linux-full` job page `job-status=completed`（run 页 completed/success；`success` 计数）。
- **采集说明**：采集时 GitHub 匿名 API 处于 403 rate-limit（core remaining 0；reset 19:20），故 CI 结论以 **run 页/ job 页 HTML + badge** 核对（completed/success + ci badge passing）；API 恢复后如回填 job 明细，以 API 为准（不改变 green 结论）。**不冒充 GHA run 之外来源**；本 run 为真实 GHA CI run。
- **计数（E4；不冒充 B5 1771；不假定）**：E4 只改 checks 夹具、**不新增/删测试**；本地实测 `checks` bin：**385 tests / 1 ignored**（`cargo test -p lanc --test checks` → **384 passed / 0 failed / 1 ignored**），与 C+2 E2 `evidence-counts` checks bin（tests 385 / ignored 1）一致；workspace 总量延续 E2 base：**tests 1753 / ignored 6 / cargo_passed 1747 / gate_expected 1749**（E4 CI 的 workspace 数字以 CI job 日志为准；如需回填到 gate 文档另记；**不写 1771**——1771 是 main B5-R25，不是 C+3）。
- **本地验证（verify；E4 worktree；Windows）**：
  - `cargo test -p lanc --test checks install` → **5 passed / 0 failed**（含 `install_sh_installs_and_uninstalls`、`installer_scripts_keep_the_documented_promises`、`target_add_file*`、`doctor_d16_*`）。
  - `cargo test -p lanc --test checks` 全量（385）：**run1 `383 passed / 1 failed / 1 ignored`**（失败 = `no_alloc_rejects_indirect_calls`；**已知 IR-28 flake**；单跑 `0.78s` 通过）；**run2 `384 passed / 0 failed / 1 ignored`** → 确认 flake、非 E4 引入（E4 未触及该测试/产品代码；与 E2 gate attempt1 同 flake）。
  - `cargo fmt --all --check` → rc0。

## 3. E4 身份/计数口径（D117 / IR-34 候选）

- **已知**：`candidate-c3` @E4 的分支 `status/manifest.json` 与 `candidate-c3-gate` 仍为 **E3 期**（manifest.commit=be292d70；candidate_c.status 写 E3；counts 仍 C+2 base）；E3→E4 仅 checks.rs test-only。
- **覆盖证据（D117）**：①**E4 CI `51314533415` success**（本文件）；②**归档 `candidate-c3-9b504a93`** README/logs/ARCHIVE-SHA256（待构建；tar manifest.commit=E4）；③**local-build provenance**（commit=E4 `9b504a93`；`run_id=local/null`；is_signed=false；is_release=false；sums_ok=true；assets=10；unlisted=0；installer=`38645def…`；**不冒充 GHA/不伪造 run_url**）；④main D115–D117 + 本文件 + readiness；⑤independent **P11 IR-34** 条目。**E4 head 固定，不新增 E5**（D117）；P11 若判 IR-34 P2（E4 身份/分支 manifest 与 head 不一致），按声明/证据评估（非产品缺陷，须闭环声明）。
- **链路口径**：E4 为 release/candidate head；E2/E3 祖先；E3 作废；B5-R25（`b7ed0596`/`c5f02341`/`28cecbb6`）非祖先；B5 不入；C+2 保留缺陷候选。

## 4. 下一步（owner；未完成）

1. **E4 CI 绿 → 触发/重打**：Lead/用户/repair **无 gh/token** → 按 **D116** 由 repair **本地重打 6 包**（Windows full/Inno/portable、Linux tar/deb/rpm；不可行如实报）+ E4 `install.sh` 第 10 项 → `SHA256SUMS` 6 行 / `SHA256SUMS-linux` 4 行 → **local-build provenance** → 归档 **`candidate-c3-9b504a93`**（10 项+ARCHIVE-SHA256/README/日志；tar commit=E4）。若用户给 token：改走 GHA `workflow_dispatch` ref=`candidate-c3`/head=`9b504a93`（**两路径不混用**）。
2. **verify（本线）**：10 项一致集（`scripts/verify-c3-10-consistency.py --items 10 --expect-commit 9b504a93 --expect-install-sha 38645def…`）→ Strict `-ExpectCommit 9b504a93`/audit-packages/clean-SDK/WSL rpm → **clean VM（E4 tar + 交付 install.sh；记录两 hash；FI-FIND 19/19 主链/回归；D4 先放 user-keep）** → readiness/29FI/证据 → independent **P11**。
3. 不写：C+3 release-ready/已发布/IR-31/32 已闭合/F-04 全过/29/29；P0 不 waiver；L2；Windows FI Lead/用户；H3 22:00；E01/E02 17/12/0/0。

---

## IR-36 / IR-37 / P11 / P12 更正与更新（2026-12-23 20:2x；verify）

- **IR-36 更正**：本文件此前“C+2 归档未动/未改/归档未被修改”的声明，**在 18:23:25–20:07:36 区间不实**——C+2 归档/audit 与 F-02 fixtures a01/a02 的 `SHA256SUMS` 被 **repair-487 干跑经 NTFS 硬链**改为 592B/6 行（verify 18:20:40 干跑用 temp 副本，非写入源；verify 未写 C+2 归档/fixtures）。Lead 20:07 已还原为 **514B/5 行 `88ff6f05…`** 并打断硬链；C+2 其余 9 文件、C+1、C 未变；**C+3 不受影响（本文件 C+3 结论/哈希/clean VM 不变）**。
- **verify 复核（20:1x）**：C+2 `ARCHIVE-SHA256` **9/9 bad=0**；C+2 `SHA256SUMS` 5/5、`SHA256SUMS-linux` 3/3；provenance `sums_ok=true`；Strict `-ExpectCommit be292d70` **OK/0**；`fsutil hardlink list` 各仅自身；`C:\tmp\c3sim2`/`c3sim-archive` 已删；fixtures a01/a02 `SHA256SUMS`=514B/88ff；**副本复跑 A01/A02 检测成立**。详见 `verify-ir36-c2-archive-recheck-2026-12-23.{md,json}`、`verify-ir36-a01a02-rerun-2026-12-23.txt`、`verify-ir36-c2-strict-2026-12-23.json`、`verify-ir36-a01-strict-2026-12-23.json`、`verify-ir36-a02-strict-2026-12-23.json`。
- **更正范围**：凡本文件（或 verify 其他 C+2 期文档）称“C+2 归档未动/未改”者，均以 `verify-ir36-c2-archive-recheck-2026-12-23.*` 为准；**C+2 归档/fixtures 后续只读**；临时 sim 必须复制、**不得硬链**真实归档/fixtures；“未动”声明须有 hash/时间校验。
- **P11（`b831db43`）**：C+3/E4 交付/10 项/clean VM 19/19 复核通过；IR-31（P0）、IR-32（P1）、IR-33、IR-34 → **CLOSED_BY_REVIEW**；IR-35（本地重打边界）OPEN；IR-36 已还原+verify 复核（待 P12）；IR-37 已更正；C+3 **未冻结/未 release-ready/未发布**（冻结待 IR-37/P12；发布由用户）；F-02/F-03 OPEN；F-04 不变；P0 不 waiver；L2。
- **IR-37**：本批已更正 clean-vm JSON `candidate/trigger`→E4 `9b504a93`（原 E3 值保留于 `metadata_correction_IR37`）；readiness c3/c2 `c3_progress`→E4/local（E3 作废、历史保留）；runbook 标 E3/`candidate-c3-f989ef49` 作废并改为 E4/`candidate-c3-9b504a93`；readiness c3 计数按 Lead 口径 **4/24/0/4/1/0 不变**（REL-08/09 PARTIAL；C+2 readiness 保留 DEFECT 2 + IR-36 注）。
- **P12**：待 independent 复核 IR-36/IR-37/IR-35/C+2 保留/C+3 不变；C+3 冻结待 IR-37/P12。

- 注：E4 范围/CI/install.sh/clean VM 结论不变；E3 作废；C+3 未冻结/未发布（冻结待 IR-37/P12）。
