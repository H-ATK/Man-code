# C+4 archive / pinned / 图标 / Linux 静态 audit：**PASS 24/24**（archive `candidate-c4-7539ff37`；pinned `7539ff37`；10 项；C+3/C+2 未动；无 R23；无 Release）— 2026-12-24 14:3x（task-48）

> 触发：Lead/repair 交付 C+4 official archive `Man大文件\candidate-c4-7539ff37`（pinned head `7539ff37ec5d92394510af6412a2b72883ec8d0b038bd9e731165bb5af0e5866`；D167；pinned tree `C:\tmp\c4-tree` HEAD=7539ff37 clean；repair 不再重打 installer）。audit 脚本 `scripts/verify-c4-audit.py`；JSON `docs/l9.5/verify-c4-audit-2026-12-24.json`（24/24 PASS、findings=[]）；raw 归档 `Man大文件\candidate-c4-7539ff37\`（repair 原始）+ `b04-c4-p20b-results\`（verify P20b）；**不代签、不发布、P0 不 waiver、L2**。

## 1. Audit 结果（`verdict=PASS`；24/24；`findings=[]`）

| 组 | 核对 | 结果 |
|---|---|---|
| archive | `candidate-c4-7539ff37` 存在；`SHA256SUMS` 全部校验；`ARCHIVE-SHA256.json` **10 items**；`ARCHIVE-README.md`/`LOCAL-BUILD.md`/`release-provenance.json`/audit/build/smoke/icon/B04 日志在 | **PASS**（10 items；sums 全 OK） |
| pinned/provenance | `release-provenance.json` commit = `7539ff37ec5d…`；`is_release=false`；`is_signed=false`；`local_build=true`；`ci.run_id=local`；`sums_ok`；`items_total=10`；`C:\tmp\c4-tree` HEAD=pinned、clean | **PASS** |
| 无 R23 | `git log 7539ff37..HEAD` = **`9b99b395`（D168 pinned 公告）+ `fee5bfc9`（R22 CI 回填 docs-only post-pin）**；无 R23 提交；archive 日志无 `B6-R23/R23/40`；C+4 构建源=pinned | **PASS**（commits_after_pin 仅 docs；R23=[]） |
| C+3/C+2 未动 | C+3 `SHA256SUMS` sha256 `98d3fd81fcfff146…`（592B）；C+2 `SHA256SUMS` sha256 `88ff6f05c64beaba…`（514B）；与记录一致；archive 未改 | **PASS** |
| 无 Release/dev-latest | `git ls-remote --tags origin` = 空；`release.yml` 无 `on.push`、3 上传 `if: false`、contents read；archive local、无 Release/dev-latest 产物、无上传 | **PASS**（API 限流未查 releases；以 workflow+tags+archive 核；历史 IR-39 已关） |
| 图标 | canonical `7b72b228…`；archive Setup exe bitmap = installed man.ico bitmap = `e5f0438c24756f1bee2b6ad2a87aa0b71a1c4c16c7d76171834eb669ef686d54`；pinned `inno.iss`：`SetupIconFile`、`UninstallDisplayIcon={app}\man.ico`、`IconFilename: "{app}\man.ico"` ×2（Docs/Uninstall）；C+4 Setup `9fd24720…` 91,416,132B；`lanc.exe` PE 图标已知限制（不嵌入） | **PASS** |
| Linux 静态 | `install.sh` sha `38645def84d79e54…`（33,373B；`--uninstall`/`--prefix`/payload validation/SBOM 检查；无 R23）；tar `3482de67…`（174,204,804B；23 entries；`bin/lanc`+LLVM clang+`sbom.spdx.json` SPDX-2.3；manifest commit pinned/llvm 23.1.7/15 files）；deb `230d823e…`（173,015,770B；36 entries；`/usr/bin/lanc`；SBOM 两路径 SPDX-2.3；control `man-lang 0.1.0`）；rpm `ca14c317…`（129,483,238B；WSL `rpm -qpl` 30 paths） | **PASS（静态）**；Linux **clean VM 运行 pending** |
| 资产 | Setup 87.2MiB、full zip `9dda7c0b…`（153,753,123B）、portable `e1442f45…`（1,947,863B）、tar、deb、rpm、install.sh、SHA256SUMS/SHA256SUMS-linux 等 10 items | **PASS** |

## 2. R22 CI / 回填（post-pin；不重打 archive）

- **R22 CI run `51517506048`**：回填 `fee5bfc9`（`docs(gap-03): B6-R22/40——R22 CI 回填（run 51517506048 success；4 job 全绿）+ IR-42 CLOSED_BY_REVIEW + 用户 13:53 本轮后暂停`）已落；git 核：`fee5bfc9` 为 pinned 之后 docs-only（HANDOFF/IR-42 文档/B6 台账/manifest/17/21/三环）；**仅 `ci`；release 未触发**（release.yml 停用）；**archive/README/JSON 保留 `R22 CI run 51517506048: pending/unconfirmed at pin`（按 pin 时点如实；不重打）**；verify 按 post-pin 回填记录同步；**未写 archive success**。
- **R20**：HOLD/不 backfill/不 clean（R22 回填与 R20 无关）；**R23** 不入 C+4（pinned 后仅 docs；无 R23 构建）。
- 限制：GitHub API 对本机 IP 限流（403）；verify 未独立查询 run API；以回填 commit + release.yml/tags/archive 核；independent P21c/Lead 复核。

## 3. 结论/边界

- **verify audit 结论：PASS（24/24；pinned/10 项/SHA/SBOM/图标/C+3+C+2 未动/无 R23/无 Release）**；**Linux clean VM 运行 pending**（phase1 已成功 staged：`C4VM_PHASE1_STAGE_DONE 2026-12-24T05:56:57Z`、`NET_UP`、`EXTRACT_OK`；phase2 离线因 runner 时序未跑；按用户暂停指令不启动新 VM；证据 `verify-c4-linux-phase1-stage.txt`/`Man大文件\c4-linux-pending\phase1.log`）；未做 rpm 原生/离线运行（静态 WSL listing 30 paths；NOTE/ENV）；**不代签**；C+4 非 release-ready；待 independent P21c/Lead；C+3/C+2 不动；C+3 旧 B04 PARTIAL 保留；不发布；P0 不 waiver；L2；暂停。

---

## D176 更新（2026-12-24 18:1x）

- archive audit PASS 24/24 / 图标 / Linux 静态仍成立；但 C+4 含 **IR-43 [P0]** → **C+4 不可验收/非 release-ready/不可关闭；final DEFERRED；不重打；P0 不 waiver**；Linux clean VM PASS 43/0/1（`verify-c4-linux-2026-12-24.*`）；R23 修复不进 C+4；C+3 冻结/C+2 只读；不发布；L2。
