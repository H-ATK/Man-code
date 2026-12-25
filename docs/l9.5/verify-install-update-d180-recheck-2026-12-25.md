# D180 复验：`1f793719` 提交/证据与 R22 后主分支状态（task-63 / D206；2026-12-25）

> **任务**：repair task-63（board task-81）D180 复验/GAP-35 残项。**只做复核/证据，不改代码**；GAP-35 保持 **OPEN**；不写“已支持/已验收”；不发布/P0 不 waiver/L2。
> **结论**：`1f793719` 内容完整（47 文件、工作树 0 不一致、在 `HEAD`/`origin/main` 祖先链上、之后无 D180 文件改动）；**从 `git archive 1f793719` 干净树重跑六套测试全部 ALL PASS**（Inno 更新 104P/0F、inno-smoke 36/0、interrupt 31/0、tar 57/0、tar 更新 91/0、deb/rpm 53/0）；与提交证据的 105P/0F 差异**仅**：干净树无真实 `dist\out` 产物 → 少 1 条 `real dist\out installer untouched` 守卫 PASS（105→104），ISCC 因源码路径长度差 11 字节（2257131/2257128→2257120/2257117）；**其余 PASS 逐条一致**。clean-env **ENV_BLOCKED**（见 `verify-install-update-d180-clean-env-2026-12-25.md`）；GAP-35 残项矩阵见 `gap-35-residual-matrix-2026-12-25.md`。
> **性质**：repair 自复验；**不是** verify/independent 独立复核，不替代 clean VM 验收，不关闭 GAP-35。

## 1. `1f793719` 提交/证据完整性审计

审计原始输出：`docs/l9.5/verify-install-update-d180-recheck-2026-12-25/evidence-integrity-audit.txt`、`audit-1f793719.txt`。

- 提交：`1f793719 feat(dist): D180 更新安装先卸载旧版再安装新版（Inno/tar/deb-rpm；task-62；GAP-35 OPEN）`；parent `e59bfca9`（B7-R20）；审计时 `HEAD=origin/main=b05cb096`（docs task-81 批次后；R23 提交前）。
- 范围：**47 文件** = 7 个实现/测试（`dist/windows/{inno.iss,update-helper.ps1,inno-upgrade-smoke.ps1}`、`dist/linux/{install.sh,install-upgrade-smoke.sh,make-update-fixture-stage.py,install-update-deb-rpm-smoke.sh}`）+ 40 个证据/文档（`docs/l9.5/verify-install-update-d180-2026-12-25.{md,json}` 与 `-{windows,linux,deb-rpm}/`）；**无**核心/WIP/C+4/C+5/C+3/C+2/候选/共享 docs。`git show --stat` 共 47 files, +2700/−150。
- 祖先/远端：`git merge-base --is-ancestor 1f793719 HEAD`=0；`… origin/main`=0；`git branch -a --contains 1f793719` 含 `main`/`origin/main`；`git log 1f793719..HEAD -- <D180 路径>` **为空**（之后无 D180 改动）。
- 工作树/提交一致：47 个路径逐文件 `git rev-parse 1f793719:<p>` == `git hash-object <p>`，**mismatch=0**；D180 路径无未提交修改（仅未跟踪 `dist/linux/__pycache__/`，未入提交）。
- 证据计数（提交日志）：Inno 更新 **105P/0F**；inno-smoke **36P/0F**；interrupt **31P/0F**；旧 Inno 对照 **81P/24F（预期 F2P）**；tar install-smoke **57P/0F**；tar upgrade **91P/0F**；旧 tar 对照 **51P/40F（预期 F2P）**；deb/rpm **53P/0F**。
- 边界记录（复核确认）：合法旧版=`install-manifest.json` 存在；旧卸载失败/未清空→中止不覆盖（Inno 退出非 0、A 完整/B 未装；tar 恢复 A）；无 manifest 中断残余→清理 stale Inno 簿记/[InstallDelete] 替换→fresh（B04 恢复保留，interrupt 31/0）；**合法旧版但 unins 损坏→中止（不再重装覆盖修复）**；tar 默认/`--update`/`--force`；deb/rpm 为包管理器升级事务（非字面旧卸载器、无 preinst 强删）；便携 zip `install.ps1` 未改；clean VM 未跑。

## 2. 从干净提交树重跑（避开 R23 WIP）

- 方法：`git archive --format=tar 1f793719 dist/windows dist/linux assets/brand/man-icon LICENSE` → `C:\tmp\d180-recheck-src`（**不含** `crates/`、`docs/`、`dist/out`，因此不含 R23 WIP `check.rs` 与任何未提交内容；TEMP 干净提交树，非 clean VM）。测试全部使用 TEMP fixtures；真实 `dist\out` 未触碰。
- 重跑时间：2026-12-25 17:53–17:59（WSL Ubuntu 26.04.1 / Windows 11 本机；主线上门期间仅用 TEMP fixture 与自有 docs 证据目录，未抢锁/未跑 cargo/check 门/未碰共享文件）。
- 原始日志：`docs/l9.5/verify-install-update-d180-recheck-2026-12-25/{windows,linux,deb-rpm}/`（`*.log.txt`；`.log` 被 `.gitignore` 忽略）。

| 测试（干净树） | 重跑 PASS/FAIL | 提交证据 PASS/FAIL | 说明 |
|---|---|---|---|
| Inno D180 更新 | **104 / 0** | 105 / 0 | 仅差 `real dist\out installer untouched` 守卫（干净树无 `dist\out`，按设计不入库）；ISCC 字节 2257131/2257128→2257120/2257117（路径短 11 字节）；其余 PASS 逐条一致 |
| Inno fresh 回归（fixture stage） | **36 / 0** | 36 / 0 | 一致 |
| Inno interrupt/B04（无 manifest 恢复） | **31 / 0** | 31 / 0 | 一致 |
| Linux tar install-smoke | **57 / 0** | 57 / 0 | 一致 |
| Linux tar upgrade-smoke（D180） | **91 / 0** | 91 / 0 | 一致 |
| deb/rpm update-smoke | **53 / 0** | 53 / 0 | 一致；rpm via `unshare -Ur` fake root |
| 旧代码 F2P 对照 | 未在本次重跑 | Inno 24F / tar 40F | 提交证据保留；本次审计计数；独立复核可复跑 |

重跑命令（复现）：
```powershell
# 干净树
git archive --format=tar -o C:\tmp\d180-recheck-1f793719.tar 1f793719 dist/windows dist/linux assets/brand/man-icon LICENSE
# Windows（TEMP fixtures；stage fixture 由 archive icon 生成）
powershell -File C:\tmp\d180-recheck-src\dist\windows\inno-upgrade-smoke.ps1 -EvidenceDir docs\l9.5\verify-install-update-d180-recheck-2026-12-25\windows
powershell -File C:\tmp\d180-recheck-src\dist\windows\inno-smoke.ps1 -StageDir C:\tmp\d180-recheck-stage -OutDir C:\tmp\d180-recheck-inno-out -EvidenceDir docs\l9.5\verify-install-update-d180-recheck-2026-12-25\windows
powershell -File C:\tmp\d180-recheck-src\dist\windows\inno-interrupt-recovery-smoke.ps1 -Json docs\l9.5\verify-install-update-d180-recheck-2026-12-25\windows\interrupt-recovery.json
# Linux（WSL）
cd /mnt/c/tmp/d180-recheck-src && sh dist/linux/install-smoke.sh
sh dist/linux/install-upgrade-smoke.sh
sh dist/linux/install-update-deb-rpm-smoke.sh --evidence-dir <recheck>/deb-rpm
```

## 3. R22 后主分支状态与 D180 关系

- B7 **22/40=55%**；R22 `f5dea3b0` 提交/门 1088.0s/1824/0/6/146+QEMU 8/8；attempt1 CI `51735550568` P-18 偶发 failure（`manc/tests/audit.rs:1103 u64_values_are_compared_as_unsigned`）；重跑 `78ec2668` run `51736958315` success（4/4；linux-full 绿）；回填 `97328c74`（docs-only 8 文件）；**R22 未 clean/未独立复核**；**IR-63/64/65/66 OPEN/v41（P0 7：IR-01/02/03/63/64/65/66）**；不预判 v42。
- **R23 审计时进行中**（audit 17:46–18:05：lock owner=`mainline B7-R23 enum payload aggregate rehome + gate 17:51:25`；`crates/l-borrow/src/check.rs` 已改未提交；无 R23 提交/报告）；R23–R40 恢复；与本任务 docs/证据无交集。
- **审计后主分支更新（2026-12-25 18:14，提交本文件前核）**：R23 已提交 **`2f5aae87`**（`fix(gap-03): B7-R23/40——新 P0 候选 IR-67：枚举 payload 聚合…`）；R23 报告/门/CI/回填/独立复核待；`1f793719` 仍为唯一 D180 提交、D180 文件未改；本文件 `HEAD` 审计快照为 `b05cb096`（R23 提交前）。
- 主分支 HEAD `b05cb096`（docs task-81 8b9cb851 R21–R22 批）；`a5f1a2ff`/`3acca603` D206 恢复；`2a6682b5` verify；`ce8bd582` D207；各提交均未触碰 D180 文件；`1f793719` 仍是 D180 唯一实现提交。
- **D180 在真实产物/候选中尚未落地**：`dist/out/ManLang-Setup-0.1.0-x64.exe` 仍为 **2026-12-22 20:46**（sha256 `788f55381eedf986…`；D180 实现前构建）；full/portable zip 同为 2026-12-22；`dist/stage` 2026-12-23；**未按 D180 重打**。C+4 pinned `candidate-c4-7539ff37` 冻结/DEFERRED；C+5=A；D180 不在 C+4/C+5；下一候选/是否纳入 D180 待 Lead/用户。`dist/windows/install.ps1`（便携 zip）最后提交 `b1d569b8`，仍 `-Force` 原地升级，未改。
- **编辑器侧**：`Man编辑器开发/设计文档/16-安装、发布与升级.md` §3.3.5、`24-Gate-E验收清单.md` GE-02-7/C-13 已含 D180 口径（`b4965c1`）；编辑器实现待 **Gate-E**；本仓/本轮无编辑器 D180 实现或证据。D180/GAP-35 主仓 14/15/19/22 已登记（`6a3ceaac`/`cb97b528`），但 `14 §3.9.10` 与 `19 D180` 的“当前状态（2026-12-24）安装器代码尚未改造”行**已过时**（实际 `1f793719` 已改代码+本机/WSL 证据）；需 Lead/docs 同步（本任务不改 14/19/22）。

## 4. 复核结论（保留项）

- `1f793719` 可复现、证据自洽、未被后续提交修改；D180 语言侧实现与口径与 Lead 确认一致；**clean VM/真实发行版/真实 full 包/编辑器/便携 zip 仍缺** → **GAP-35 OPEN**，不得写“更新已支持/已验收”。
- 本次复验为 **repair 自复验**（fixture/TEMP + 干净提交树），**不替代** verify/independent 独立复核与 clean VM 验收；不代签、不关闭。
- 未验证/限制详见 `gap-35-residual-matrix-2026-12-25.md`；clean-env 尝试详见 `verify-install-update-d180-clean-env-2026-12-25.md`。
