# 修复 489（新窗口 485–524 / 项目 489）：D115/E4 修订同步——E3 作废、C+3 候选/release head=E4（2026-12-23）

> 修复 AI 新窗口（485–524）第 5 轮；项目 **489**；goal 轮次 2/40。
> 来源：**D115**（`ef98a32f`；`docs/l9.5/candidate-c3-decision-2026-12-23.md` §5）；HANDOFF「C+3 CI 提醒（18:4x）」。
> 本轮无代码改动：`install.sh`/`c3_postprocess.ps1` 不变；同步 D115/E4 到 C+3 请求/待修/证据，避免误用 E3 触发 release。

## 1. D115 事实（Lead 决定）

- **E3 `f989ef49` CI 红**：Linux-full `cargo test` + windows Tests 均在 `install_sh_installs_and_uninstalls`（`crates/lanc/tests/checks.rs:2357`）失败——`manifest.json has no verifiable files/bytes/sha256 list`。**根因**：repair-485 新 `install.sh` 要求 `manifest.json.files`（path/bytes/sha256），而 E3/C+2 测试树仍用旧 install 假包夹具（与 B5-R25 尝试1 同根因；主线 `b7ed0596` 已修 test-only 夹具）。
- **决定**：**C+3 候选/release head = E4 = E3 + 仅 `crates/lanc/tests/checks.rs` 的 test-only install 夹具 hunk（来自 `b7ed0596`）**。
  - 允许例外仅此 test-only fixture；**不含 B5 编译器/运行时/产品代码、不含 CI/workflow、不含其他 crates**；**E3 作废**（CI 红、不发布/不触发 release/不进 P11 交付）；**E4 须 CI 全绿**；`install.sh` 仍 `38645def…`（变则重冻结+重跑 19/19+clean VM）。
  - E2→E4 diff = repair-485 delta（install.sh/smokes/docs/l6/l7/待修/acceptance）+ E3 身份/证据 + 仅 checks.rs test-only 夹具；base=E2 `be292d70`；tar commit=E4；归档 `candidate-c3-<E4>`；10 项/clean VM/P11 按 D114。
  - 流程：verify 在 `candidate-c3` 加 E4（仅 test-only hunk）、push（不 force）；跑 CI 确认绿；**release 触发仍缺 gh/token → repair/用户触发，或显式本地重打+归档**。
- 修复侧对 CI 红的判断：**新 `install.sh` fail-closed 行为正确**（无 `files` 的 manifest → 拒绝未校验 payload）；应更新测试假包夹具（主线 b7ed0596/E4），**不应**放宽 install.sh 校验（否则退回 FI-FIND-01 静默损坏安装）。**install.sh 不改**。

## 2. 修复侧同步

- **C+3 请求（488）更新为 E4**：等 verify push E4 到 `candidate-c3` 且 CI 绿 → Lead/用户 `workflow_dispatch` ref=`candidate-c3`（head=E4）→ 9 资产 → `dist/c3_postprocess.ps1 -Commit <E4> -RunId <run> -ArchiveDir "Man大文件\candidate-c3-<E4>"` → 上传 install.sh/SHA256SUMS/release-provenance.json → verify 下载 10 项（**E4 tar + 交付 install.sh `38645def…`**）→ independent P11（核 E4 diff 仅允许项、无 B5 产品/其他 crates/CI、CI success、tests 计数实测、install.sh hash、10 项/clean VM 两 hash、C+2 保留）→ Lead 冻结。
- **不得用 E3** 触发 release/归档/交付；`candidate-c3` 分支 head 在 E4 push 前仍是 E3（`f989ef49`）——触发前必须确认 head=E4。
- `dist/c3_postprocess.ps1`：无需改动（`-Commit` 传 E4；归档名 `candidate-c3-<E4>`）；干跑证据（487）仍有效（机制验证）。
- 其他待修/边界不变：F-02 余项/IR-29/临时目录/§18.8/H3/29FI；C/C+1/C+2 保留；C+2 不可 release-ready；C+3 未构建/冻结/发布；**Gate-L 未过、无发布、1.0 未完成**。

## 3. 当前状态（18:53 核对；如实）

- `origin/candidate-c3` 仍 `f989ef49`（E3）；**E4 尚未 push**（待 verify）。
- `main` = `ef98a32f`（D115 docs）；`main` 上 CI/release 因连续 main push 有多个 in_progress run（chaos of main push triggers；**非 C+3**；`release #543` head `fa51d4a8` main）。
- **无 candidate-c3 的 `workflow_dispatch` run**；修复侧无 gh/token；用户已选「由 Lead/你触发 candidate-c3 release」——**待 E4 push 且 CI 绿后，用 E4 head 触发**。
- 证据：本节 `docs/l6/repair-489-e4-update-2026-12-23.md`；索引 489；acceptance §0.4；待修 C+3 追加 D115/E4。
