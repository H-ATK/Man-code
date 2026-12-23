# 候选 C+2 本地全量门记录（candidate-c2 @ dee27428）

> Lead 2026-12-23；**C+2 证据/候选，不是 Gate-L/1.0 通过或发布声明**。C+2 尚未 release/冻结最终；C/C+1 归档保留为缺陷证据；B5-R1–R23+ 不入 C+2（IR-23）。

- **分支**：`candidate-c2`（从 C+1 E=`6881e9a3`）
- **源/打包 commit F2b**：`dee27428`（`dee27428c2d942bf12b9d0e796db7703c3a3d7cddf16ada5d47d97e7fc3b8d53`）= C+1 E + repair 482/483：`dist/package.ps1`（显式 debug 仅 ucrtd/libucrtd；SDK release libs 全量 454；requiredLibs 守卫）+ `dist/windows/clean-sdk-link-smoke.ps1`（含 `-RequireAll28`）+ `docs/l7/release-clean-sdk-link-smoke.md`；父 F2=`849fe8df`（base C+1 E=`6881e9a3`）
- **范围**：`git diff --name-only 6881e9a3..F2b` = 3 文件（package.ps1、clean-sdk-link-smoke.ps1、release-clean-sdk-link-smoke.md）；无 `crates/`、`Cargo.*`、`.github/workflows/ci.yml`、`scripts/check.ps1`、B5 代码。
- **证据 commit E2**：本记录 + `status/manifest.json` + `docs/l9.5/evidence-counts.json` 所在子提交（仅 manifest/EV/counts/gate docs；代码/打包树同 F2b；`manifest.commit=F2b`，源 commit 约定；C+2 候选/发布标识=E2，源=F2b）。
- **门 attempt 1（失败，如实记录）**：2026-12-23 **12:19:41 → 12:27:28**；`scripts\check.cmd` → **FAILED exit 1**；唯一失败 `no_alloc_rejects_indirect_calls`（`crates/lanc/tests/checks.rs`；预期 `E-UNSUPPORTED`/`间接调用`/`g` 诊断断言）；同一测试**单独重跑通过（0.83s）**；C+2 crates/Cargo 与 C+1 完全一致（C+1 门 1749/0/6 通过）；当时 Win11 VM/其它负载在跑，且另有测试 >60s；判断为并行负载下的 flake（不掩盖；attempt1 原始日志保留）。
- **门 attempt 2（通过；计数依据）**：2026-12-23 **12:28:45 → 12:45:04**（约 979s）；`candidate-c2` @ `dee27428`；`scripts\check.cmd` → **QUALITY GATE PASSED / exit 0**
  - `test result` 汇总：**1749 passed / 0 failed / 6 ignored**
  - `evidence-counts`：tests **1753** / ignored **6** / cargo-passed **1747** / gate_expected **1749** / explicit_ignored_reruns **2** / bins **129**
  - QEMU boot smoke 段在门内执行并通过；本次本地门日志**未单列 QEMU 8/8**，不把 8/8 作为 C+2 本地门结论（C+2 release/Linux CI 的 QEMU/audit 另记）。
  - 工作树提交前干净；`dist/out`/`dist/stage` 未被本门写入/覆盖；C/C+1 归档未动；B5 不入。
- **C+2 CI（F2 push）**：`51244156779` completed/success（F2=849fe8df；四 job 中 ubuntu/arm/windows/linux-full）；F2b push 后的 CI 待回填；C+2 release 待用户 dispatch（`candidate-c2`）。

## 边界/未完成

- **C+2 counts 已实测于 C+2 source tree（attempt2；attempt1 flake 记录）**；`manifest.commit=F2b`（源）；E2 仅 manifest/EV/counts/gate；C+2 候选/发布标识=E2；independent P8 复核该约定。
- **C+2 release 尚未触发**：需 push `candidate-c2` + `workflow_dispatch`；9 项一致/Strict/provenance/审计/归档、clean Win11 full+Inno `lanc build hello` 复测、clean-SDK smoke（`-RequireAll28`/inventory）、WSL rpm、verify V-481、independent P8 均待完成。
- **F-03/F-04/F-02/IR-26/IR-27/IR-22/H3-overnight/29 FI/P0 仍 OPEN**；F-01 保持 CLOSED_BY_REVIEW（元数据独立）；C/C+1 归档保留；C+1 非 release-ready；Gate-L NOT PASSED；1.0 未完成；无发布；VM≠真机；P0 不 waiver；L2。
