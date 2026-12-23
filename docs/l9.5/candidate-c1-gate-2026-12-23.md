# 候选 C+1 本地全量门记录（candidate-c1 @ 1f0e715c）

> Lead 2026-12-23 晨；**C+1 证据/候选，不是 Gate-L/1.0 通过或发布声明**。C+1 尚未 release、未冻结最终；C 固定 `b1d569b8`/归档不动；B5-R1–R20 不入 C+1（IR-23）。

- **分支**：`candidate-c1`（从 C=`b1d569b8`）
- **源/打包 commit F**：`1f0e715c`（`1f0e715cc603d289922dfb2a73e73312fd44bc6797479b6e8fa3fa5bab441eed`）= repair 481 fix（仅 `dist/linux` 10 文件；Linux tar/deb/rpm SBOM+LICENSE）；父=`b1d569b8`
- **范围**：`git diff --name-only b1d569b8..F` = 仅 `dist/linux/*`；无 `crates/`、`Cargo.*`、`.github/workflows/ci.yml`、`scripts/check.ps1`、B5 代码；无 post-C 文档夹带。
- **证据 commit E**：本记录 + `status/manifest.json` + `docs/l9.5/evidence-counts.json` 所在的子提交（仅 manifest/EV/docs；**代码/打包树同 F**；E 的哈希见分支/提交记录；`manifest.commit=F`，源 commit 约定）。
- **门时间**：2026-12-23 **07:47:39 → 08:01:21**（约 822s）
- **命令/结果**：`scripts\check.cmd` → **QUALITY GATE PASSED / exit 0**

## 实测 counts（C+1 source tree，不抄 C/B5）

- `test result` 汇总：**1749 passed / 0 failed / 6 ignored**（QEMU smoke / H1 fuzz 等包含在门内）
- `evidence-counts`：tests **1753** / ignored **6** / cargo-passed **1747** / gate_expected **1749** / explicit_ignored_reruns **2** / bins **129**
- 与 C（b1d569b8）口径一致（C 为 1749/0/6/146；C+1 仅加 dist/linux、无语言测试变化；以本次实测为准）
- **QEMU boot smoke** 段在门内执行且通过；本次本地门日志**未单列 QEMU 8/8**，不把 8/8 作为 C+1 本地门结论（C+1 release/Linux CI 的 QEMU/audit 结果另记）。
- 工作树在提交前干净；`dist/out`/`dist/stage` 未被本门写入/覆盖；C 归档未动。

## 边界/未完成

- **C+1 counts 已实测于 C+1 source tree**；`manifest.commit` 采用 **source commit F=1f0e715c**（`manifest` 不能包含自身哈希；证据 commit E 为子提交，仅 manifest/EV/docs；C+1 候选/发布标识 = E，源 commit = F；independent task-21 复核该 convention）。
- **C+1 release 尚未触发**（需 push `candidate-c1` + `workflow_dispatch`；无 gh/token，等用户点 GitHub Actions 或提供 token）；9 项一致/Strict/provenance/审计/归档、WSL rpm、verify V-481、independent task-21 均待完成。
- **F-01/F-03/F-04/IR-22/IR-23/F-02 余项保持 OPEN**；EV-MANIFEST 在 C+1 更新为 source commit F，但 `EV/counts/manifest` 仍待 verify/independent 在 C+1 复审；H3-overnight missing；H3/Fedora/RHEL/arm64/真机/物理/Windows 交互仍待/ENV_BLOCKED。
- Gate-L NOT PASSED；1.0 未完成；无发布；P0 不 waiver；L2 保持；VM≠真机。
