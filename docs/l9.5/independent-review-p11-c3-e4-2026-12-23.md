# 独立评审 P11：C+3/E4 本地重打交付、10 项审计与 FI-FIND-01/02 闭合意见（2026-12-23 19:5x–20:3x）

> 角色：独立评审 AI `independent-review`（task-6，L2 只读审计）。触发：Lead 19:58 正式通知（verify 证据 `27d0d355`；归档 `Man大文件\candidate-c3-9b504a93`；verify 交接）。依据：**D114–D117**（`d3dd07c2`/`969f12cd`/`ef98a32f`/`ba579df1`/`ea765098`；19 §4.37–§4.40；C+3 决策 §1–§7）、P10 定稿（`59b643d5`）、repair-485/491、verify `27d0d355`/`dacfd1b5`、C+2/C+3 归档与 E4 分支。
> **结论（P11 定稿；不代签/不写全过/不发布；P0 不 waiver；L2）**：
> - **C+3/E4 交付面**：E4=`9b504a93`（E3 `f989ef49` 作废）、E2→E4 17 文件、E3→E4 仅 `crates/lanc/tests/checks.rs` test-only 夹具（+82/−11）；**E4 CI `51314533415` = success（P11 经 GitHub API 独立确认）**；`install.sh`=`38645def…` 未变；无 B5/其他 crates/CI；**本地重打（D116）归档 `candidate-c3-9b504a93` 10 项独立复算一致**（10/10 ARCHIVE-SHA256、sums 6/4、local provenance、tar `dc6e629c` commit=E4 且不含 installer）；verify 10 项/Strict/audit-packages/WSL rpm/clean-SDK/**clean VM 19/19（D4 user-keep 闭环）** 与 P11 独立抽核一致。
> - **FI-FIND-01（P0/IR-31）→ `CLOSED_BY_REVIEW`（P0 关闭 1；残余限制见 §6/§10；非全过/非 waiver）**；**FI-FIND-02（P1/IR-32）→ `CLOSED_BY_REVIEW`**；**IR-33 → `CLOSED_BY_REVIEW`**；**IR-34 → `CLOSED_BY_REVIEW`（P2；E4 覆盖证据齐全）**。
> - **新增/更新**：**IR-36 [P1] OPEN**——**C+2 归档（及 audit）`SHA256SUMS` 于 18:23:25 被改为 6 行（含 `install.sh`；C+2 无 install.sh），与 `ARCHIVE-SHA256`/`provenance` 记录冲突**（原 5 行 CRLF 514B、sha `88ff6f05…` 可还原；“C+2 归档未动”声明不实）；**IR-37 [P2] OPEN**——verify C+3 证据中 E3 期残留（clean VM JSON `candidate/trigger` 写 `E4=f989ef49`；readiness `c3_progress` E3 期；runbook E3 期未标作废；md/审计实际为 E4）；**IR-35 [P2] OPEN**——本地重打验证边界（非 GHA/同机构建；Linux musl 静态交叉+C+2 LLVM 工具；Windows 资产未 clean Win11 复测；C+3 Rocky/RHEL/Fedora 未复测；clean-SDK env 代理）；**IR-28** 在 E4 本地检查复现（run1 flake→run2 干净；E4 CI 绿），保持 OPEN。
> - **状态**：**Gate-L NOT PASSED；1.0 未完成；C+3 未冻结/未 release-ready/未发布；无发布；P0 不 waiver；L2**。C+3 的 10 项交付、10 项一致集、clean VM 与 FI 修复证据成立；**但 C+2 归档完整性（IR-36）必须先还原**，且 F-03/F-02 仍 OPEN（F-02 余项/H3/29 FI/Windows FI/P0/IR-22/29/35/36/37/签核）。C+2 在 IR-36 还原前不能称“归档未动/完整保留为缺陷候选”。

## 1. 输入/方法/边界

- **输入**：E4 `9b504a93`（`candidate-c3`，parent E3 `f989ef49`）、E2 `be292d70`；归档 `Man大文件\candidate-c3-9b504a93`（10 项 + ARCHIVE-SHA256/README/LOCAL-BUILD/日志/审计附件）及 `-audit`；C+2/C+1/C 归档；verify `27d0d355`/`dacfd1b5`、`verify-c3-*`、`candidate-c3-e4-gate-*`、`verify-release-readiness-2026-12-23-c3.*`、`verify-c3-clean-vm-*`；repair-485/487/490/491/493/494；D114–D117；F-04 记录；29 FI 计划。
- **独立动作（只读）**：`git diff/merge-base/cat-file`（E4/E3/E2）；GitHub API 读 run `51314533415`；归档 10 文件逐字节 sha256 与 `ARCHIVE-SHA256`/`SHA256SUMS`/`SHA256SUMS-linux`/provenance 交叉复算；Strict 独立跑（归档目录与 audit 目录，`-NoWrite`）；tar/full zip/portable/install.sh 独立解包检查；C+2/C+1/C 归档完整性与 mtime 核；verify JSON/raw 交叉读。
- **未做/边界**：未修改任何被审对象/归档/清单/共享文件；未跑 cargo/check/QEMU/构建（E4 CI 以 API 结果为准）；未抢/未释放锁；仅写 `docs/l9.5/independent-review-*`。本报告不替代 clean VM/CI/Lead 验收，不代签发布/冻结。

## 2. E4 身份、范围与 CI（独立核）

| 项 | 核验结果 |
|---|---|
| E4 | `9b504a935b7b12dfb8260fbba82ce7a59e1523e8d29595639352f2fa1a4263c2`（`origin/candidate-c3`；E4=release head；不新增 E5） |
| 祖先 | E2 `be292d70` ✓、E3 `f989ef49` ✓ 均为 E4 祖先；B5 `b7ed0596`/`c5f02341`/`28cecbb6` **均非** E4 祖先 |
| E3→E4 | **仅 `crates/lanc/tests/checks.rs`（+82/−11=93 行）**：`install_sh_installs_and_uninstalls` 夹具改真实 `manifest.files`（bin/lanc、README.md、mans.toml 哈希）+ 仅在无原生 sha256 工具时提供 stub/PATH；`#[test]` 测试文件、无产品/编译/运行时代码 |
| E2→E4 | **17 文件**：`crates/lanc/tests/checks.rs`、`dist/linux/install.sh`、`install-smoke.sh`、`install-upgrade-smoke.sh`、`docs/l6/repair-485-*`×3、`docs/l6/repair-index-480-519.md`、`docs/l7/{acceptance-18.8,release-candidate-assets,release-fault-injection-smoke-linux}.md`、`docs/l9.5/{candidate-c3-gate,evidence-counts,verify-c3-smoke-install,verify-c3-smoke-upgrade}`、`status/manifest.json`、`规划清单/Man语言-待修清单.md` |
| 允许/禁止 | crates 仅 `tests/checks.rs`；无 `.github/workflows`、`scripts/check.ps1`、`Cargo.*`、`dist/windows`、`dist/package.ps1` 改动（tree 与 E2 相同）；无 B5 产品/其他 crates；C/C+1/C+2 未静默改（C+2 归档例外见 IR-36） |
| install.sh | E4=`38645def84d79e5476d32696fb871fb8a3419ebc6a94e2e71ed9c2cd2fb382a1`（33,373B）=E3=`28cecbb6`=verify 复测/交付 hash；未变→无需重冻结/重跑；E2 旧=`bd6cdfae…`（20,840B） |
| E4 CI | **run `51314533415`（ci #1426，event=push，branch=candidate-c3，head=9b504a93）；completed/success；run 10:54:36Z–11:07:47Z**——P11 经 `api.github.com/repos/H-ATK/Man-code/actions/runs/51314533415` **HTTP 200 独立确认**（verify gate 文档记录采集时匿名 API 403，以 run/job HTML+badge 核对；现两者一致） |
| E4 本地检查（verify gate） | install 5/0；`checks` bin：run1 383 passed/1 failed/1 ignored（`no_alloc_rejects_indirect_calls`，0.78s 单跑过=IR-28 flake）→ run2 384/0/1；fmt rc0；workspace 计数沿用 E2 base **tests 1753/ignored 6/cargo_passed 1747/gate_expected 1749**（**未重跑 C+3 全量门；不写 B5 1771**） |
| E3 作废 | E3 CI 红（`install_sh_installs_and_uninstalls`：旧夹具 `manifest.files:[]` 被新 install.sh fail-closed 拒绝；同 R25 尝试1）；E3 无资产/不进 P11 |
| 身份口径（IR-34） | 分支 `candidate-c3` @E4 的 `manifest`/`candidate_c.status`/`c3_note`/counts/`candidate-c3-gate` 仍 E3 期（D117 已知）；以 E4 CI+归档 README/LOCAL-BUILD/ARCHIVE-SHA256/logs/local provenance+main D115–D117+verify E4 gate/readiness+P11 覆盖；**E4 覆盖证据齐全 → IR-34 `CLOSED_BY_REVIEW`（P2）**；“资产=10”口径澄清：provenance assets=9（9 个可哈希资产=6 包+install.sh+2 sums），items_total=10（含 provenance 自身，不能自哈希），unlisted=[]（D116 “assets=10”按 items_total 理解；README/repair-493/verify 已声明） |

## 3. 交付归档与 10 项一致集（P11 独立复算）

**归档**：`C:\Users\20823\Desktop\Man大文件\candidate-c3-9b504a93`（10 项 + ARCHIVE-SHA256/README/LOCAL-BUILD/构建·smoke·审计日志/audit 附件）；`-audit` 为干净 10 项目录。**非 GHA release；未上 dev-latest；dev-latest 为 main B5 线（R25/R26），非 C+3。**

| # | 项 | bytes | sha256（P11 独立复算与 ARCHIVE/sums 一致） |
|---|---|---|---|
| 1 | `man-lang-0.1.0-linux-x86_64-full.tar.gz` | 174,092,736 | `dc6e629c6a46c828c917a589582ed1376df92363c080bd37597cb2e5af870354` |
| 2 | `man-lang_0.1.0_amd64.deb` | 172,912,320 | `5ee3366af206ba13bc80333904fbccff0b8e9b450a3b05b1717fef9de33d4403` |
| 3 | `man-lang-0.1.0-1.x86_64.rpm` | 129,349,747 | `d51b8ea7e39bc3ead74d8860c060f991614daa23645594812955336bb7920c7b` |
| 4 | `man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip` | 153,577,381 | `5ef6190c6aa0f447f66a5c2e28f7ee87166c257c8c625ae3ff3e9f696ba75792` |
| 5 | `man-lang-0.1.0-x86_64-pc-windows-msvc-portable.zip` | 1,772,127 | `7b9c00599033735408331255990baefa2e855518db5bfca663889d87e5fa0018` |
| 6 | `ManLang-Setup-0.1.0-x64.exe` | 91,195,647 | `fb79f43c41d2b09b913db417aef10c7c575b4e93e3fd0f19f04ede7a02c07f54` |
| 7 | `install.sh`（第 10 资产） | 33,373 | `38645def84d79e5476d32696fb871fb8a3419ebc6a94e2e71ed9c2cd2fb382a1` |
| 8 | `SHA256SUMS`（6 行：install.sh/deb/rpm/full/portable/Inno） | 592 | `98d3fd81fcff…`（`ARCHIVE-SHA256` 记录） |
| 9 | `SHA256SUMS-linux`（4 行：install.sh/deb/rpm/tar） | 372 | `993b933a9aaa…` |
| 10 | `release-provenance.json` | 12,319 | `7189d5026fc5…` |

- **P11 独立复算**：10/10 文件 sha256/bytes 与 `ARCHIVE-SHA256` 一致（bad=0）；`SHA256SUMS` 6/6、`SHA256SUMS-linux` 4/4 逐行匹配（bad=0）；`install.sh` 在 6/4 两表均 `38645def…`；C+3 归档整体自洽。
- **provenance（local-build 显式）**：`commit=9b504a93`、`local_build=true`、`kind=local-rebuild-candidate`、`ci.run_id=local`、`run_url=""`、`is_signed=false`、`is_release=false`、`assets=9`、`items_total=10`、`sums_ok=true`、`unlisted=0`、`audit.findings=0/expect=9b504a93`；**不冒充 GHA、无伪造 run_url**。`ARCHIVE-SHA256`：files=10、release_identifier=9b504a93、commit=E4、e3_void=f98949…、base_candidate_c2=be292d70、repair_485=28cecbb6、install_sh=38645def、local_build=true、release_run=local、e4_ci_run=51314533415。
- **tar**：23 entries / 15 files；`manifest.commit=E4`、llvm 23.1.7、`kind=portable-tar-full`；**install.sh 条目=0**；解包 manifest 与 E4 一致。
- **full zip**：477 entries；464 libs（um 454 / uuid 9；Uuid.Lib 等）；crt bundled；`manifest.commit=E4`、llvm 23.1.7；**本地 PS 构建用反斜杠条目名**（C+2 GHA 用 `/`；clean-SDK 脚本已归一化 477/464/454/uuid9/28-28 PASS；本地重打差异，见 IR-35）。
- **portable**：7 entries、commit=E4；**Inno**：full stage 本地构建（E4），repair `inno-smoke -Full` ALL PASS。
- **install.sh 静态核**：含 `verify_package_payload`（manifest files path/bytes/sha256、列表非空且含 bin/lanc、缺文件/字节不符/sha 不符→`payload validation failed` rc1）、`verify_installed_tree`、`cleanup_fresh`、回滚恢复树校验/`AUTOMATIC RESTORE FAILED`、`--clean-partial` 别名等；与 repair-485 交付一致。
- **Strict 独立跑**：归档目录 `OK/exit 0`（unlisted 仅 20 个文档/日志/审计/extras；10 项全部入表）；`-audit` 干净目录 `OK/exit 0`（unlisted 仅 `release-provenance.json`；rpm payload 本机无 rpm2cpio 的限制 note，WSL rpm 已单独验）→ 与 verify `verify-c3-strict`（OK/0）一致。

## 4. verify 审计、clean VM 与 readiness（交叉核）

- **10 项一致集**：`verify-c3-10-consistency` PASS 14/0（P11 独立复算一致）。
- **audit-packages**：OK/0（tar/deb/rpm 三包 manifest.commit=E4；`SHA256SUMS-linux` 4 项含 install.sh；`install.sh` 非包内项 audited=false 合理）。
- **WSL rpm**：`verify-c3-rpm-wsl-raw` pass=23 / fail=0 / skip=0（rpm --root 安装/查询/卸载/SBOM/零残留；rpm sha `d51b8ea7…`）。
- **clean-SDK**：inventory 477/464/454/uuid9/28-28 PASS；RunHello 为 **env 代理**（非 clean Win11 实机）PASS。
- **clean VM（`verify-c3-clean-vm-2026-12-23.*`）**：**19/19 PASS**（Ubuntu 24.04.5 clean VM、QEMU TCG、离线、root；**E4 tar `dc6e629c…` + 交付 install.sh `38645def…`**，tar installer entries=0）。
  - A：E4 fresh rc0/doctor 0/0/装载身份 E4；B：C+3 上损坏 C+2 `--force` rc1 旧 E4 完整；有效 C+2 回滚；C+2 上损坏 C+2/C+3 rc1；有效 C+2→C+3 升级/回滚；`--uninstall` 零残留；C：fresh 损坏 lanc/README 拒绝且无半装；D：**真 220MB loop ENOSPC 自动清理无半装**、旧 installer 半装基线、plain `--uninstall` 拒绝+指引、**`--uninstall --force` 保留用户文件（D4=keep-me 闭环）**、`--clean-partial`；E：损坏 manifest 拒绝、非 root /opt 拒绝、`--modify-path` 成对、零残留。
  - P11 读 raw/JSON：`result.checks_total=19 pass=19 fail=0`；verdict 目标正确。**JSON 元数据 `candidate/trigger` 仍写 `E4=f989ef49`（E3）**——见 IR-37；md/实际 tar/installer/检查为 E4。
- **readiness c3**（`verify-release-readiness-2026-12-23-c3.*`）：**33 checks；EVIDENCE 4 / PARTIAL 24 / MISSING 0 / ENV_BLOCKED 4 / BLOCKED 1 / NOT_RUN 0 / DEFECT 0**；REL-08/REL-09 → PARTIAL（C+3 已修+复测；IR-31/32 本 P11 闭合）；**C+2 保留 DEFECT 2**（`c2_reference`）；`gate_l=NOT_PASSED`；`release_status=NO_RELEASED_VERSION`；C+3 非 release-ready/未发布；F-04 不变/F-03/F-02 OPEN；29 FI 17/12/0/0。**c3_progress 仍 E3 期** → IR-37。
- **29 FI**：17 EXECUTED / 12 PARTIAL / 0 NEEDS_MAINLINE / 0 NEEDS_DRILL（E01 EXECUTED；E02 PARTIAL=H3 8h 今晚 22:00；C03 已限定 PASS）；A 7/7；Windows clean VM 注入待 Lead/用户；物理/arm64/真实断电待；**非 29/29**。
- **H3**：今晚 **22:00** 已重排，**未启动**（20:0x 时）；E02 依赖；不提前关/不伪造。

## 5. FI-FIND-01/02 闭合意见（本 P11 正式意见；非代签/非全过）

### 5.1 FI-FIND-01（D01；P0；IR-31）→ **CLOSED_BY_REVIEW**
- **缺陷**：install.sh 升级/回滚不校验 payload；0 字节 `bin/lanc` 包 `--force` rc0 静默损坏；`--version`/doctor 无输出 rc0。
- **修复**：repair-485 `28cecbb6`（install.sh `38645def…`）——入前 `verify_package_payload`（manifest.files path/bytes/sha256；非空且含 bin/lanc；失败 rc1 旧安装不动）；复制后 `verify_installed_tree`+`lanc --version` 自检；失败→升级回滚/fresh 清理；回滚恢复树对照旧 manifest 校验（失败→`AUTOMATIC RESTORE FAILED` 且保留备份，不再被 trap 删）；tar 级损坏既有捕获保留；`--force` 语义保留。
- **交付/复测证据**：E4 CI success（API 独立确认）；smokes 57/70 ALL PASS（WSL；F2P 旧 installer 42P/15F、57P/13F）；WSL 真实 C+2 tar 22/0；**clean VM C+3 19/19**（B1–B4：损坏 incoming/旧包 `--force` 均 rc1 且旧安装完整、有效包升级/回滚；C1/C2 fresh 损坏拒绝且无半装；A 正常 fresh/doctor）；verify 10 项一致/Strict/audit-packages/WSL rpm；P11 独立复算归档/静态核 install.sh/审阅 clean VM 原始结果。
- **残余限制（随闭合保留，不豁免）**：①rollback 恢复树损坏负例仅在 repair fixtures，clean VM 未对真 tar 注入；②VM/QEMU TCG 非物理；③local rebuild 非 GHA、Windows 资产/C+3 其他发行版边界（IR-35）；④install.sh 与 tar 分离（用户须同取 10 项；文档/README/获取校验已写）；⑤old installer `bd6cdfae…` 仅作基线；⑥E3 作废、E3 CI 红不作为交付；⑦F-02/F-03 仍 OPEN；⑧IR-36/37 归档/证据卫生不改变本闭合但须处理。
- **意见**：**修复已实现并在交付面（E4 tar+交付 install.sh）clean VM 复测通过；P0 缺陷闭合（CLOSED_BY_REVIEW）**。**P0 不 waiver** 仍适用于 Gate-L P0（GAP-03/07/25；IR-01/02/03）与 29 FI/P0-loss 余项；本闭合不等于 F-03 关闭/发布就绪。

### 5.2 FI-FIND-02（B08；P1；IR-32）→ **CLOSED_BY_REVIEW**
- **缺陷**：Linux fresh 220MB ENOSPC 留半装（无 manifest）；`--uninstall`/`--force` 拒绝；手工 rm。
- **修复**：fresh 失败 `cleanup_fresh`（删 profile 块/$libdir/$bindir/lanc/创建目录/空 root；保留产品路径外用户文件）；半装 plain `--uninstall` 拒绝+指引；`--uninstall --force`/`--clean-partial` 显式清理；旧 manifest 损坏/路径逃逸语义保留。
- **证据**：clean VM D1 真 220MB loop ENOSPC → `cleanup: partial fresh install removed (user files kept)`、无半装、loop 仅 lost+found；D2 旧 installer 半装基线复现；D3 plain 拒绝+指引；**D4 `--uninstall --force` 时 loop 写满前放置 `/opt/small/user-keep.txt` → `keep-me` 保留（D4 限制在 C+3 clean VM 闭合）**；D5 `--clean-partial`；C1/C2 fresh 损坏；smoke 57/70（含 ulimit -f 模拟 ENOSPC/F2P）；verify/repair 证据；P11 独立审阅。
- **残余限制**：220MB loop ENOSPC（非真断电/其他配额路径；Linux 后期硬中断另见 `verify-f02-late-stage-interruption` 限定）；rollback 恢复树负例仅 fixtures；VM；local rebuild（IR-35）；E3 作废；F-02 余项/F-03 不因此关闭；IR-36/37 卫生项。
- **意见**：**CLOSED_BY_REVIEW（P1）**；F-02/F-03 仍 OPEN（F-02 余项/H3/29 FI/P0/Windows FI/IR-22/29/35/36/37/签核）。

## 6. IR 状态变更（P11）

- **IR-31 [P0] → CLOSED_BY_REVIEW**（§5.1；P0 关闭 1；残余限制保留）。
- **IR-32 [P1] → CLOSED_BY_REVIEW**（§5.2）。
- **IR-33 [P2] → CLOSED_BY_REVIEW**：F-04 L43–L45 已同步（P10 定稿/repair-485/19/19/C+3/29 FI 16/11/2/0→17/12/0/0/H3 22:00）；readiness c3 已更新并反映 C+3；readiness 部分已 DEFECT 2→c3；残余（F-04 状态行）已收敛；F-04 仍 CLOSED_WITH_LIMITATIONS 不变（非全过）。
- **IR-34 [P2] → CLOSED_BY_REVIEW**：E4 分支 manifest/gate/counts 的 E3 期已知（D117）；E4 覆盖证据齐全（E4 CI API success、归档 README/LOCAL-BUILD/ARCHIVE-SHA256/logs/local provenance、main D115–D117、verify E4 gate/readiness、P11）；不新增 E5；不冒充 GHA；资产=9/items_total=10 口径已声明；残余（verify E3 期元数据残留）另立 IR-37。
- **IR-35 [P2] OPEN（新）**：C+3 本地重打验证边界（详见 §7.1）。
- **IR-36 [P1] OPEN（新）**：C+2 归档/audit `SHA256SUMS` 被改（详见 §7.2）。
- **IR-37 [P2] OPEN（新）**：verify E3 期残留元数据（详见 §7.3）。
- **IR-28 [P2] OPEN**（更新）：E4 本地 `checks` 全量 run1 383/1（`no_alloc_rejects_indirect_calls` flake；0.78s 单跑过）→ run2 384/0/1；E4 CI 绿；与 E2 attempt1 同 flake；非 E4 引入；**仍 OPEN（triage）**。
- **IR-24 [P2] OPEN**：H3 今晚 22:00（未启动）；E02 PARTIAL；EV-H3 缺。
- **IR-29 [P2] OPEN**：D16/F-02 smoke/docs 口径；未变。
- **其余**：IR-01/02/03 P0 OPEN；IR-04/08/16/22 FIXED；IR-09/10/11/12 PARTIAL；IR-05/06/07/13/14/15/17/18/19/20/21/23/25/26/27/30 保持原状态（IR-06 带限制关闭）。
- **IR-09（F-03）**：F-03 OPEN（F-02 余项/H3/29 FI/Windows FI/P0/IR-22/29/35/36/37/签核）；C+3 候选≠F-03 关闭。
- **IR-04（readiness）**：c3 4/24/0/4/1/0（DEFECT 0；REL-08/09 PARTIAL→P11 已给闭合意见；C+2 保留 DEFECT 2）；剩余 H3/29 FI/Windows FI/C+3 冻结/F-02/F-03/IR-35/36/37；FIXED 保持（C+3 后由 verify 回填）。

## 7. 新发现详述

### 7.1 IR-35 [P2] OPEN：C+3 本地重打（D116）验证/构建边界
- **事实**：C+3 六包为 repair 在**同一 Windows 主机**本地构建（LOCAL-BUILD.md：Windows 10 + WSL2；19:05–19:17；LLVM 23.1.7；Inno 6；Windows `crt-static`；**Linux `lanc` 为 Windows 上 musl 静态交叉构建**，Linux 打包 LLVM 工具取自 **C+2 捆绑分发包**解出；C+3 包 hash 与 C+2 GHA 包不同（如 full 153,577,381B vs 157,188,490B；tar `dc6e629c` vs `b5d58f0d`；deb/rpm/portable/Inno 均新 hash））；**非 GHA 构建**（无 CI 构建/签名/release；`run_id=local`；未上 dev-latest）。
- **验证边界**：clean VM 仅 **Ubuntu 24.04.5**（C+3/E4 tar+交付 install.sh，19/19）；**C+3 Windows 资产（full/portable/Inno 新 hash）未在 clean Win11 复测**（C+2 clean Win11 为旧证据；C+3 仅 clean-SDK inventory + RunHello（**env 代理**）+ inno-smoke）；**C+3 Rocky/RHEL/Fedora 未复测**（F-04 的 RHEL/Rocky 10+/9、Fedora 43 证据属 C+2 GHA 原生 glibc 构建；C+3 Linux 为 musl 静态交叉）；clean VM 未覆盖物理/真实断电/arm64/其他发行版/真磁盘满（loop 220MB）。
- **影响**：不否证 FI-31/32 闭合（修复/交付面/clean VM 成立）；**限制 C+3 的“与 C+2 同验证面”声明**；F-03/F-04 保持 OPEN/带限制关闭；C+3 非 release-ready；发布/冻结由 Lead/用户决定时应明示该边界。
- **闭环条件**：①C+3 Windows full/Inno/portable 在 clean Win11 复测（或 Lead/用户书面接受 C+2 证据+同源 crates+clean-SDK/inno-smoke 替代并记录）；②若 C+3 仍主张 Rocky/RHEL/Fedora 支持→C+3 musl 构建在对应 clean OS 复测，或明确降级/限定支持并同步文档（F-04 限制）；③记录 full zip 反斜杠条目（PS 本地构建）与 clean-SDK 归一化；④发布前处理（不阻断 P11 的 FI 闭合意见）。**非产品缺陷；P2。**

### 7.2 IR-36 [P1] OPEN：C+2 归档（及 audit）`SHA256SUMS` 被改，破坏“C+2 归档未动/完整保留”
- **事实（P11 独立核）**：
  - `candidate-c2-be292d70\SHA256SUMS` 与 `candidate-c2-be292d70-audit\SHA256SUMS` 均为 **592B / 6 行、mtime 2026-12-23 18:23:25**；内容 = `install.sh 38645def…` + C+2 五包（deb `a1bf8ec8`、rpm `d57859f5`、full `2bf9c95a`、portable `a40e4a18`、Inno `faef1cec`）；**C+2 归档/audit 并无 install.sh**。
  - C+2 `ARCHIVE-SHA256.json`（13:03:07，未变）记录原 `SHA256SUMS`：**`88ff6f05c64beabaa59eca75444d534a35eca5759686d94e308824f1aa537029`，514B**；实际 `24cae21e507f…` → **ARCHIVE-SHA256 校验 bad=1**。
  - C+2 `release-provenance.json`（13:00:09，未变）`sha256sums` 同样记录 `88ff6f05…`/514B、`sums_ok=true` → **provenance 与现文件不一致**。
  - C+2 其余 9 个 ARCHIVE 文件（6 包、`SHA256SUMS-linux` 291B/`0a6015ac`、provenance、ARCHIVE-SHA256、README、日志）未变（mtime 13:00–13:06；hash 与 ARCHIVE 一致）；`C+1` 归档 9/9 hash 校验通过；`C` 归档未变（文件/时间 12/22）。
  - 原 5 行内容可**逐字节还原**：deb/rpm/full/portable/Inno 五包行、**CRLF**、UTF-8、尾 CRLF → sha `88ff6f05c64b…`、514B（P11 已复算命中）。
  - 时间/内容与 **18:20–18:23 的 10 项工具干跑**相符（repair-487 dryrun 的 6 行 `SHA256SUMS` 即“= C+2 archive 值 + install.sh”；verify 10th-asset dryrun 18:20:40）；疑为干跑/工具**误写 C+2 归档/audit**（具体 owner：verify/repair 定位）。
- **违反/影响**：D114–D117 反复要求“C+2 归档保留/未动”；verify `verify-c3-full-audit`、repair-493/494、Lead/verify 交接均称“C+2 归档未动”→ **不实**；C+2 作为“缺陷/证据候选”的归档完整性受损（`ARCHIVE-SHA256`/provenance 校验失败）；P11 **不能确认“C+2 归档未动”**。**不影响 C+3 归档自洽（10/10 独立复算通过）与 IR-31/32 闭合**。
- **处置/闭环**：①**还原** C+2 归档与 audit 的 `SHA256SUMS` 为原 5 行 CRLF（514B；sha `88ff6f05c64b…`）→ 复跑 C+2 `ARCHIVE-SHA256` bad=0、provenance `sums_ok=true` 复验；②定位 18:23:25 写入来源（干跑脚本是否指向真实归档；`c3_postprocess.ps1`/10-consistency/临时目录与归档隔离）；③更正“C+2 归档未动”声明并记录事件（防再发）；④恢复前 C+2 不得称“完整保留/未动”；⑤C+3 不需改动（其归档独立自洽）；⑥P11 复核（P12/补证）后关闭。**P1 证据完整性；非产品缺陷；不改变 C+3/FI 结论。**

### 7.3 IR-37 [P2] OPEN：verify C+3 证据中的 E3 期残留元数据
- **事实**：①`verify-c3-clean-vm-2026-12-23.json` 的 `candidate`/`trigger` 仍写 **`E4=f989ef49`**（E3）；但 `result`（19/19，A2 装 E4 `9b504a93`）、`verdict`、tar `dc6e629c`/installer `38645def`、md 均为 E4；②`verify-release-readiness-2026-12-23-c3.json` 的 `c3_progress` 仍 E3 期（“E3 已 push；等 workflow_dispatch ref=candidate-c3（E3）…”、source 3258dd67），而 summary/checks/`gate` 已是 E4/C+3 4/24/0/4/1/0；③`verify-c3-runbook-2026-12-23.md` 为 E3 期（`f989ef49`/`candidate-c3-f989ef49`），未标“已作废/被 D115–D117 取代”；④`verify-c3-10th-asset-tool-dryrun` 为历史干跑（E3 install.sh），已注“非 C+3 结果”，可接受；⑤`verify-c3-full-audit` `e3_void=f989ef49`、md、Strict/audit/clean-VM 实际 expect=9b504a93 均正确。
- **影响**：低（实际审计/clean VM/哈希均为 E4；P11 以实测/hash/expected 判定）；但易误读；与 IR-34 的“E4 覆盖声明”不一致。
- **处置/闭环**：verify 更正/回填 clean VM JSON `candidate/trigger` 为 E4 `9b504a93`（或加 `metadata_correction` 说明+保留原始）；readiness c3 `c3_progress` 更新为 E4/local（或标历史）；runbook 标“E3 作废/被 D117 取代”；保留历史原文可追溯；P11/P12 复核后关闭。**P2 证据卫生；非产品缺陷。**

## 8. 计数与总判定（P11）

- **发现总数 37**：`CLOSED_BY_REVIEW` **19**（P0 1：IR-31；P1 6：IR-05/07/15/20/26/32；P2 12：IR-13/14/17/18/19/21/23/25/27/30/33/34）；`CLOSED_WITH_LIMITATIONS (user signoff)` 1（IR-06 F-04）；`FIXED_AWAITING_REVIEW` 4（IR-04/08/16/22）；`PARTIAL` 4（IR-09/10/11/12）；**`OPEN` 9**（**P0 3**：IR-01/02/03；**P1 1**：IR-36；**P2 5**：IR-24/28/29/35/37）。
- **P0**：IR-31 已 CLOSED_BY_REVIEW（P0 关闭 1）；**Gate-L P0（IR-01/02/03；GAP-03/07/25）与 29 FI/P0-loss 余项（E01/E02、H3、Windows FI、物理等）仍 OPEN；P0 不 waiver**。
- **FI**：FI-FIND-01（P0/IR-31）与 FI-FIND-02（P1/IR-32）**闭合意见=CLOSED_BY_REVIEW**（带残余限制；不代签/不写全过）；**F-03/F-02 仍 OPEN**；**F-04 保持 CLOSED_WITH_LIMITATIONS（非全过）**；F-01 closed。
- **C+3**：E4 交付面/10 项/clean VM/CI 证据成立 → **P11 复核通过（限于“C+3 候选交付与 FI 闭合意见”）**；**C+3 未冻结、非 release-ready、未发布**（冻结/发布由 Lead/用户决定；发布由用户决定）；C+2 保留缺陷候选（**IR-36 还原前完整性存疑**）；C/C+1 保留；B5 不入 C+3（仅 checks.rs test-only 夹具）；E3 作废；**dev-latest 为 B5 线（R25/R26），非 C+3**；无 GHA release/C+3 资产未上传。
- **readiness**：c3 4/24/0/4/1/0（REL-08/09 PARTIAL；C+2 DEFECT 2）；`gate_l=NOT_PASSED`；`release_status=NO_RELEASED_VERSION`；**release_gate_ready=false**；建议 verify 按 P11 回填 REL-08/09 与 C+2 注记（含 IR-36）。
- **29 FI**：17/12/0/0；E01 EXECUTED/E02 PARTIAL；C03 限定 PASS；H3 22:00；**不是 29/29**。
- **总判定**：**Gate-L NOT PASSED；1.0 未完成；C+3 非 release-ready/未发布；无发布；P0 不 waiver；L2**。

## 9. 后续条件（Lead/verify/repair/用户）

1. **IR-36（P1，优先）**：还原 C+2 归档+audit `SHA256SUMS`（5 行 CRLF；514B；`88ff6f05c64b…`）→ `ARCHIVE-SHA256` bad=0/provenance 复验；定位 18:23:25 来源；更正“C+2 归档未动”声明；P11/P12 复核。
2. **IR-37（P2）**：verify 更正/标注 E3 期元数据（clean VM JSON candidate/trigger、readiness c3_progress、runbook）；保留历史可追溯。
3. **IR-35（P2）**：C+3 Windows clean Win11 FI 批次（Lead/用户）；若主张 Rocky/RHEL/Fedora 支持→C+3 musl 复测或限定并同步；clean-SDK env 代理/VM 边界如实保留；F-03/F-04 不因此关闭。
4. **H3 22:00 / E02**：H3 8h（C+2 worktree）今晚 22:00；完成→E02/H3/29 FI（17/12/0/0→…）；不写 29/29；P0（E01/E02）不 waiver。
5. **F-03/F-02/F-04**：F-03/F-02 保持 OPEN（F-02 余项/H3/29 FI/P0/Windows FI/IR-22/29/35/36/37/签核）；F-04 带限制关闭不变。
6. **C+3 冻结/发布**：由 Lead/用户决定（P11 复核意见：交付/10 项/clean VM/FI 闭合成立；IR-36 还原与 IR-37 卫生项应在冻结/发布前处理；发布由用户决定）；不写 release-ready/发布/29/29/F-04 全过/Gate-L/1.0。
7. **manifest/文档回填**：P11 状态 v11/矩阵/候选 C §14/复评计划 §19；Lead 同步 manifest（IR-31/32/33/34 closed、IR-35/36/37 open、C+3 候选/E4/本地重打/IR-36 事件/readiness/29FI/H3）；F-04 L43–L45 “P11 待”回填；verify readiness c3 REL-08/09 与 C+2 注记；C+2 归档还原记录。
8. **P12 触发**：IR-36 还原+复核、IR-37 更正、H3/E02、Windows clean VM FI、C+3 冻结/发布决定后。

## 10. 残余限制逐项（P11 必列）

- **D116 本地重打**：非 GHA/同机构建（Windows 10+WSL2；19:05–19:17）；`run_id=local`、`run_url=""`、无签名/非 release；未上 dev-latest；C+3 六包 hash 与 C+2 不同；构建可复现性/第三方构建证据弱于 GHA。
- **Linux 构建差异**：`lanc` 为 Windows 上 musl 静态交叉；LLVM 工具取自 C+2 捆绑；C+3 Rocky/RHEL/Fedora 未复测；clean VM 仅 Ubuntu 24.04.5。
- **Windows 资产**：full/portable/Inno 新 hash，未 clean Win11 复测；clean-SDK inventory + RunHello（env 代理）+ inno-smoke；full zip 反斜杠条目（PS 本地构建）；Windows FI 批次待 Lead/用户。
- **clean VM**：QEMU TCG 非物理；离线 Ubuntu 24.04.5；220MB loop ENOSPC；rollback 恢复树损坏负例仅 fixtures；旧 installer `bd6cdfae…` 仅基线；旧半装基线仅 D2。
- **交付面**：install.sh 与 tar 分离（10 项须同取；README/校验已写）；E3 作废；本地重打包未走 GHA release；dev-latest 非 C+3。
- **证据/过程**：IR-36（C+2 归档 SHA256SUMS 被改）；IR-37（verify E3 期元数据）；IR-28 flake（E4 本地 run1）；C+2 保留缺陷候选；无 GHA dispatch E4（未混用）。
- **未关闭项**：F-03/F-02 OPEN；F-04 带限制；H3 未跑；29 FI 17/12/0/0（E02/H3、Windows FI、物理/arm64/真实断电）；P0/IR-01/02/03、IR-24/28/29/35/36/37；IR-09–12 PARTIAL；签核/L2/L3。
- **不写**：29/29、F-04 全过、C+2/C+3 release-ready、已发布、Gate-L 通过、1.0 完成、IR-31/32 已闭合但无可核证据、任何 waiver。

## 11. 证据索引

- **E4 CI**：`https://github.com/H-ATK/Man-code/actions/runs/51314533415`（API：`https://api.github.com/repos/H-ATK/Man-code/actions/runs/51314533415`，HTTP 200，completed/success，event=push，branch=candidate-c3，head=`9b504a93`）；`docs/l9.5/candidate-c3-e4-gate-2026-12-23.{md,json}`。
- **交付归档**：`Man大文件\candidate-c3-9b504a93`（10 项 + `ARCHIVE-SHA256.json`/`ARCHIVE-README.md`/`LOCAL-BUILD.md`/构建·smoke 日志）；`-audit` 干净 10 项；C+2/C+1/C 归档。
- **verify**：`docs/l9.5/verify-c3-full-audit-2026-12-23.{md,json}`、`verify-c3-10-consistency-2026-12-23.json`、`verify-c3-strict-2026-12-23.json`、`verify-c3-audit-packages-2026-12-23.json`、`verify-c3-rpm-wsl-raw-2026-12-23.txt`、`verify-c3-clean-sdk-{inventory,runhello}-2026-12-23.json`、`verify-c3-clean-vm-2026-12-23.{md,json,raw}`、`verify-release-readiness-2026-12-23-c3.{md,json}`；main `27d0d355`/`dacfd1b5`。
- **repair**：`28cecbb6`（485）、`fa51d4a8`（487）、`ac34d63a`（490）、`70dcad69`（491）、`a21ed910`（492）、`ae6b7b9e`（493）、`5eadfbfb`（494）；`docs/l6/repair-491-*`、`repair-493-*`、`repair-494-*`。
- **决策**：`ef98a32f`（D115）、`ba579df1`（D116）、`ea765098`（D117）；`19 §4.38–§4.40`；`candidate-c3-decision-2026-12-23.md §5–§7`；`candidate-c3-gate-2026-12-23.md`（E3 期）；`f04-closure-with-limitations-2026-12-23.md`。
- **P11 独立复算命令（摘要）**：`git diff --name-status f989ef49..9b504a93`（仅 checks.rs）；`git diff be292d70..9b504a93`（17 文件）；`git cat-file blob …install.sh`（38645def）；`Get-FileHash`/`ARCHIVE-SHA256`（10/10）；`SHA256SUMS`/`SHA256SUMS-linux`（6/4）；`install-verify-artifacts.ps1 -Strict -NoWrite`（归档与 audit）；`tarfile`/`ZipFile` 解包核（23/15、477/464/454/uuid9、commit=E4、无 install.sh）；C+2 归档 mtime/`ARCHIVE-SHA256`（bad=1 定位）与原 5 行 CRLF 还原 hash 复算（`88ff6f05…`）；GitHub API run 51314533415；clean VM JSON `result 19/19`/readiness c3 `4/24/0/4/1/0`。

## 12. P11 签署与限制

- 本意见为**独立评审 L2 只读复核**：确认 C+3/E4 交付归档 10 项自洽、E4 CI 绿、clean VM 19/19（E4 tar+交付 install.sh）、FI-FIND-01/02 修复证据足以给出 `CLOSED_BY_REVIEW` 意见；**不代签** Lead/用户验收、不宣告 C+3 release-ready/冻结/发布、不宣告 F-03/F-02/F-04 全过、不宣告 Gate-L/1.0 完成；P0 不 waiver；L2。
- **P11 发现 IR-36（C+2 归档被改，P1）与 IR-37（verify E3 元数据，P2）须由 owner 处理并复核；IR-35（本地重打边界，P2）须在冻结/发布前明示或补证**。
- 本报告仅写 `docs/l9.5/independent-review-*`；未改被审对象/归档/清单/共享；未运行 cargo/check/QEMU/构建；未抢/未释锁。
