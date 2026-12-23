# 修复 490（新窗口 485–524 / 项目 490）：E4 预核（D115；C+3 候选/release head）——2026-12-23

> 修复 AI 新窗口（485–524）第 6 轮；项目 **490**；goal 轮次 3/40。
> 来源：D115（`ef98a32f`）；verify 已将 E4 push 到 `candidate-c3`。本轮只读预核（不改被审对象、不改 C/C+1/C+2），把 E4 的 diff 范围/install.sh hash/CI 状态核清，供 release 触发与 P11 使用；**E4 CI 未绿前不触发 release**。

## 1. E4 身份与允许范围（实测）

- **E4 = `9b504a935b7b12dfb8260fbba82ce7a59e1523e8d29595639352f2fa1a4263c2`**（`origin/candidate-c3`；父 = E3 `f989ef49`；subject：`fix(candidate-c3): E4——仅 crates/lanc/tests/checks.rs test-only install 夹具（来自 B5-R25 b7ed0596…）`）。
- **E4 vs E3**：仅 `crates/lanc/tests/checks.rs`（+82/−11）——对应 `b7ed0596` 的 install 假包夹具 hunk（manifest.files 真实哈希 + sha256 stub/PATH）；无其他文件。
- **E2 → E4 变更文件（17 个）**：`crates/lanc/tests/checks.rs`、`dist/linux/install.sh`、`dist/linux/install-smoke.sh`、`dist/linux/install-upgrade-smoke.sh`、`docs/l6/repair-485-*`（md/json/logs）、`docs/l6/repair-index-480-519.md`、`docs/l7/acceptance-18.8.md`、`docs/l7/release-candidate-assets-2026-12-22.md`、`docs/l7/release-fault-injection-smoke-linux.md`、`docs/l9.5/candidate-c3-gate-2026-12-23.md`、`docs/l9.5/evidence-counts.json`、`docs/l9.5/verify-c3-smoke-install-2026-12-23.txt`、`docs/l9.5/verify-c3-smoke-upgrade-2026-12-23.txt`、`status/manifest.json`、`规划清单/Man语言-待修清单.md`。
  - **crates 仅 `crates/lanc/tests/checks.rs`（测试文件；无产品代码）**；**无 `.github/`/CI/workflow 改动**；**无 B5 其他 crates/产品**；C/C+1/C+2 归档/MD 未动。→ 符合 D115 允许例外。
- **install.sh hash（raw blob sha256）**：E4 = **`38645def84d79e54…`**（= E3 = `28cecbb6`；33,373B）✓；E2 旧 `bd6cdfaec33e2d90…`（20,840B）。`install.sh` 未变 → 无需重冻结/重跑 19/19/clean VM（按 D115/D114）。
- 证据：`docs/l6/repair-490-e4-precheck-2026-12-23.json`。

## 2. CI / release 状态（截至 18:55）

- **CI run `#1426`（`candidate-c3`, head `9b504a93`）queued**（前面有多条 main push 的 CI `#1421–1425` + release `#543`；main 连续 push 导致队列拥堵，非 C+3）。**E4 CI 结果未出** → 不触发 release。
- 尚无 `candidate-c3` 的 `workflow_dispatch` run；修复侧 `GH_TOKEN/GITHUB_TOKEN` unset、无 `gh` → 触发/上传仍需 **Lead/用户**（用户已选「由 Lead/你触发」）。
- **触发条件（务必）**：**E4 CI success** 后，`workflow_dispatch` **ref=`candidate-c3`**，确认 head = **`9b504a93`**（不是 E3 `f989ef49`）；得 9 资产；修复侧/Lead 执行 `dist/c3_postprocess.ps1 -Commit 9b504a93… -RunId <C+3 run> -ArchiveDir "Man大文件\candidate-c3-9b504a93"` → 10 项 + sums(6)/provenance(assets=9)/归档；上传 install.sh/SHA256SUMS/release-provenance.json（token）；verify 下载 10 项（**E4 tar + 交付 install.sh `38645def…`**）→ clean VM（FI 19/19 主链 + C+3 fresh/升级/回滚/卸载/零残留）→ **independent P11**（核 E4 diff 仅允许项/无 B5 产品/其他 crates/CI、E4 CI 绿、tests 计数实测、install.sh hash、10 项/clean VM 两 hash、C+2 保留）→ Lead 冻结。
- 注：main 上 release `#543` 等为 main push 触发（dev-latest rolling），**不是 C+3**；C+3 以 `candidate-c3` E4 dispatch 的 run + 归档 `candidate-c3-9b504a93` 为准。

## 3. 边界 / 待修

- **E4 CI 绿** 未出、**C+3 未构建/未冻结/未发布**、**P11 未做**；C+2 保留缺陷候选/不可 release-ready；C/C+1/C+2 未动；**Gate-L 未过、无发布、1.0 未完成**。
- 修复侧：E4 预核 PASS（范围/hash）；待 CI #1426 绿 → Lead/用户触发 dispatch → 我执行 post-process+归档（或 Lead 给 9 资产目录）；上传仍需 token。
- 其他待修（F-02 余项/IR-29/临时目录/§18.8/H3/29FI）按 owner/verify/环境。
