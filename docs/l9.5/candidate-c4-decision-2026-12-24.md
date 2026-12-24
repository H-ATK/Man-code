# C+4 内部候选决策（D167；2026-12-24）

> **用户 13:3x「按你的建议来」→ 批准启动 C+4 内部候选**（Lead 建议）。
> **不发布、不重打 C+3、发布冻结不变**；C+3 = E4 `9b504a93` 保持冻结；C+4 仅**内部候选/非 release-ready**；不建/不更新 GitHub Release/dev-latest/pre-release/Assets；`release.yml` 保持停用。

## 1. 前提（已满足）

- **IR-42 → CLOSED_BY_REVIEW（P0）**：R21 `4c6c80c2` 修复；verify 11/11 + P21 24/24；R21 CI run `51512273795` success + 回填 `dd410ec0`；docs R-12 更正 `d83dba06`（非 R20）；R22 `a62031e6` 归因闭证（R18/R19/R20 各 5/11、R21 11/11；R18/R19 复现确认；R20 非引入者）；R20 HOLD/不 backfill/不 clean。
- **IR-41 → CLOSED_BY_REVIEW（P1）；FI-FIND-05 关闭**：repair `89e7dfbe`/`4c014919`（`[InstallDelete]`+`[UninstallDelete]`）；P20b clean Win11 VM **Fresh/A/B/L 全 PASS**；verify `8aeed473`；full-fix docs `297df6c0`。
- **B04 fixed-build → EXECUTED_VERIFY（限定；非 C+3）**；C+3/E4 旧构建 B04-PARTIAL 保留；29FI **28/1/0/0**（E03 PARTIAL；非 29/29）；readiness c3 **4/24**；v26 **42/CLOSED 26/OPEN 7**（P0 3：IR-01/02/03；P1 0；P2 4）。
- **D153 Man 图标**：彼岸花种子；`assets/brand/man-icon/`（ICO/PNG/白底/preview）；安装器/快捷方式/打包接入已实现（repair task-35）。

## 2. 范围

**纳入 C+4**：
- 当前主线 **B6 R1–R22**（含 R21 IR-42 hotfix、R22 归因闭证；GAP-03/GL-11c 仍 OPEN；B6 不入 C+3 的历史口径改为 C+4 纳入 B6 当前状态——**C+4 不是 C+3 的重打，也不是 release**）。
- **D153 图标**：安装器 `SetupIconFile`、开始菜单/卸载快捷方式 `IconFilename`、`UninstallDisplayIcon`、`man.ico` 打包/SBOM/D16。
- **B04 installer fix**：`[InstallDelete]`/`[UninstallDelete]` 清理陈旧 `unins???.*`；Legacy 旧 C3 中断→C+4 新装→单一 `unins000`。
- 既有安全/借阅修复与测试（borrow 64、测试 1796、R21/R22 回归）。

**不纳入/延后**：
- **R23+**（不得混入 C+4；主线 R23 可在 pinned base 之后继续，但不能进入 C+4 构建）。
- **R20 回填**：保持 HOLD/不 backfill/不 clean；C+4 含 R21/R22 修复，不含 R20 回填记录。
- **R-03（termcheck --help）/ R-11（hashmap_entries 03↔18）**：记录为已知项，后续处理；不作为 C+4 阻断；`binary_stale` 在 C+4 重建后复跑。
- **`lanc.exe` PE 资源图标**：仍未嵌入（需 `crates/lanc` + build.rs/winresource 或等价）；C+4 已知限制；安装器/快捷方式图标已接入；不得宣称 exe 自身带图标。
- **E03-Windows**：仍 PARTIAL；C+4 不关闭。
- 其他 Gate-L 设计清单项（GAP-07/25、GL-11c 余项等）不因 C+4 关闭；Gate-L 未过、1.0 未完成。

## 3. 基线（pinned base）

- **R22 `a62031e6`** + **R22 CI/backfill**（CI run `51517506048`；仅 `ci`；release 未触发；**回填提交待落**）。
- **pinned head 由 Lead 在 R22 CI/回填后公布；repair 必须以该 pinned commit（或等价只读 worktree）构建 C+4，不得混入 R23/其他 WIP**。
- C+4 源码/构建/归档记录 pinned head；C+3/C+2 归档不动（C+3 10/10 `98d3fd81…`；C+2 9/9 `88ff6f05…`）。

## 4. 产物（本地/内部；不发布）

- **Linux**：沿用 C+3 10 资产口径（tar/deb/SBOM/`install.sh` 等）；`install.sh` 校验/卸载/零残留；包/SBOM 与 pinned head 对应。
- **Windows full installer**：真实 full stage + 真实 `inno.iss`；含 D153 图标 + B04 unins 修复；`inno-smoke` / `inno-upgrade-smoke` / `inno-interrupt-recovery-smoke`；`man.ico` hash/bitmap 断言；B04 P20b runbook（用 C+4 installer）。
- **归档**：`Man大文件\candidate-c4-<head>\`（候选归档/README/provenance/SHA256SUMS/audit）；C+3/C+2 归档不改；不入库大文件；不建 Release/dev-latest。
- 候选 ID：`C+4`（archival dir 另记 head）；**非 release-ready**。

## 5. 验证与验收（内部候选口径；不代签）

1. **clean Win11 VM**：C+4 **official full installer** 跑 P20b（Fresh/A/B/L；单一 `unins000.exe+.dat`；无 unins001/额外；reg/菜单 target=`unins000.exe`；卸载 exit0；prefix/unins/menu/reg/path 全清；fresh clean；Legacy 旧 C3 中断→C+4 新装→单一 000）；图标 visual/setup/快捷方式/man.ico 断言（安装器/开始菜单/卸载；`lanc.exe` PE 限制注明）。
2. **Linux clean VM**：C+4 tar/deb/`install.sh` 安装/卸载/零残留/SBOM/包校验；环境不可用如实 ENV_BLOCKED。
3. **包/安装器 smoke**：`inno-smoke`（full/真实 dist/out 或隔离）、`inno-upgrade-smoke`、`inno-interrupt-recovery-smoke`、Linux 包/归档 audit。
4. **29FI/readiness C+4 口径**：C+3 旧 B04 PARTIAL 保留；C+4 B04 fixed-build PASS；E03 PARTIAL；非 29/29；readiness c3 4/24 保持；C+4 独立记录，不冒充 C+3；B04 fixed-build（non-C+3）→ C+4 candidate 需 clean VM 复核。
5. **独立审计**：independent P21c/P22 审 C+4 范围/基线/构建/归档/clean VM/29FI/readiness；不代签；不宣告 release-ready。
6. **发布**：继续冻结；不发布、不 dev-latest、不 Release；正式发布仍待全清单+全测试/验收+用户明确同意。

## 6. 角色/任务

- **Lead**：本决策；pinned head 公布；归档/状态同步；最终验收/用户沟通；不写 Man 代码。
- **主线**：R22 CI/回填 + pinned base 保持；R23 在 base 之后独立推进（不得混入 C+4）；C+4 期间不做无关 core 变更（必要 hotfix 另报）；R-03/R-11 后续。
- **repair（task-47）**：C+4 构建/归档（Linux 10 资产 + Windows full installer + provenance/SHA + smoke）；C+3/C+2 不动；不发布。
- **verify（task-48）**：C+4 clean Win11 P20b/图标、Linux clean VM、29FI/readiness/归档 audit；R22 CI/回填核；不代签。
- **independent（task-44/P21c）**：C+4 范围/构建/归档/clean VM/29FI/readiness/关闭口径审计；v27；不代签。
- **docs（后续）**：C+4 同步（范围/结果/29FI/readiness/HTML）；不写 GL-05/06/07 关闭/29/29/发布。
- **用户**：release 授权；C+4 内部候选不发布。

## 7. 不变/红线

- **C+3 E4 `9b504a93` 冻结不重打**；C+2 只读。
- **无发布/无 Release/无 dev-latest**；`release.yml` 停用；IR-39/40 CLOSED。
- **Gate-L 未过；1.0 未完成；P0 不 waiver；L2**；GAP-03/07/25、GL-11c OPEN；E03 PARTIAL；F-03/F-02 OPEN；F-04 CWL。
- **不写 C+4 release-ready/已发布/已采用**；不把 C+4 当 C+3 的替换发布。
