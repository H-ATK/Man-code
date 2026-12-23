# 修复 493（新窗口 485–524 / 项目 493）：C+3/E4 本地重打完成通知 + P11 核对索引（通知 verify / Lead / independent；2026-12-23）

> 修复 AI 新窗口（485–524）第 9 轮；项目 **493**；goal 轮次 5/40。
> 回应用户 19:3x 指示「按 D116/D117 开始 C+3 本地重打（E4 9b504a93，CI 已绿）… 完成后通知 verify/Lead/independent」：**已完成（项目 491，`70dcad69`）**；本文件为**完成通知 + P11 核对索引**。
> 通知渠道：本 repo 文档（`docs/l6/repair-491/492/493-*`、待修 C+3/FI/F-03、acceptance §0.4、candidate-assets §10）+ 用户转达。**verify 已读取归档并完成全 10 项审计**（见 §3）；**Lead 已回填 491/E4 状态**（`4e88e263`）；**independent P11 请以本索引 + 491/492 证据 + verify `verify-c3-*` 为准**。

## 1. 完成事实（D116/D117；非 GHA、已声明本地重打）

- **候选**：C+3；**head = E4 `9b504a935b7b12dfb8260fbba82ce7a59e1523e8d29595639352f2fa1a4263c2`**（`candidate-c3`；**E3 `f989ef49` 作废**；无 B5 产品/其他 crates/CI；E3→E4 仅 `crates/lanc/tests/checks.rs` test-only 93 行）；**E4 CI run `51314533415` = success 全绿**（linux-full、test ubuntu-24.04-arm、ubuntu-latest、windows-latest）。
- **归档**：**`Man大文件\candidate-c3-9b504a93`**。
- **10 项**（= 9 资产 + `release-provenance.json`）：
  - 6 包：`man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip`（153,577,381B；`5ef6190c…`）、`…-portable.zip`（1,772,127B；`7b9c0059…`）、`ManLang-Setup-0.1.0-x64.exe`（91,195,647B；`fb79f43c…`）、`man-lang-0.1.0-linux-x86_64-full.tar.gz`（174,092,736B；`dc6e629c…`；manifest.commit=E4、llvm 23.1.7、15 files、**不含 installer**）、`man-lang_0.1.0_amd64.deb`（172,912,320B；`5ee3366a…`）、`man-lang-0.1.0-1.x86_64.rpm`（129,349,747B；`d51b8ea7…`）；
  - `install.sh`（**第 10 项**；33,373B；sha256 **`38645def84d79e5476d32696fb871fb8a3419ebc6a94e2e71ed9c2cd2fb382a1`** = E4 = `28cecbb6` = verify 19/19 快照；**tar 不含**）；
  - `SHA256SUMS`（**6 行**：full/portable/Inno/deb/rpm/install.sh；592B；`98d3fd81…`）；
  - `SHA256SUMS-linux`（**4 行**：tar/deb/rpm/install.sh；372B；`993b933a…`）；
  - `release-provenance.json`（12,319B；`7189d502…`；**local-build 语义**：commit=E4；`local_build=true`；`kind=local-rebuild-candidate`；`ci.run_id=local`；`run_url=""`；`assets=9`；`items_total=10`；sums_ok=true；unlisted=[]；is_signed=false；is_release=false；audit findings=0；installer sha=`38645def…`）。
  - 证据 extras：`ARCHIVE-SHA256.json`（files=10）、`ARCHIVE-README.md`、`LOCAL-BUILD.md`、6 包构建日志、`smoke-wsl-e4-tar-installer.log`、`smoke-win-inno-full.log`、`install-verify-artifacts*.json`/logs、`postprocess-step.log`。
- **关于 “assets=10”**（D116/D117 措辞）：**10 项 = 9 资产 + `release-provenance.json`**；provenance 不能包含自身哈希，故 `assets=9`、`items_total=10`（与 C+2 “9 项 = 8 资产 + provenance / assets=8” 口径一致）；verify `verify-c3-10-consistency` 已按此核过（`provenance-assets` True、`items_total`=10）并接受。README/LOCAL-BUILD/JSON 均已写明。
- **未做**：**未上传 dev-latest**（本地重打）；无 GHA run/run_url；不冒充 GHA；C/C+1/C+2 未动；C+2 保留缺陷候选。

## 2. 构建口径（本地差异，已声明；详见归档 `LOCAL-BUILD.md`+日志）

- Windows：E4 worktree `package.ps1 -Full`（static-CRT lanc，`MAN_COMMIT=E4`）→ full zip；`-SkipBuild` → portable；`-Full -SkipBuild -KeepStage` → re-stage full；`ISCC` → Inno；本地 `inno-smoke -Full` **ALL PASS**（141s）。
- Linux：E4 `lanc` musl 静态交叉构建（Windows host；`RUSTFLAGS=-C linker=rust-lld`；`--version`=E4）；`package-full.sh`（`LLVM_BIN`=C+2 捆绑 LLVM 23.1.7 工具解出）；`make-deb`/`make-rpm`（WSL）→ tar/deb/rpm。
- 本地 WSL smoke（归档 E4 tar + 交付 install.sh）：tar 17 文件/installer 不在 tar；lanc commit E4+LLVM 23.1.7；install rc0（payload validation 15）；**doctor 0/0**；0B `bin/lanc` `--force` rc1 拒绝且 E4 安装完整；卸载仅留用户文件；hello rc0；最终卸载零残留。
- 工具（main 收口工具变更）：`dist/c3_postprocess.ps1`（D116 本地模式）、`dist/provenance.ps1 -LocalBuild`；**E4 树保持 `9b504a93` 固定、不新增 E5**。

## 3. verify 独立审计（已读归档；`docs/l9.5/verify-c3-*`，19:22–19:36）

- **10 项一致集**：**PASS 14/0**（items=10、sums 6/4 逐行、并集=6 二进制+install.sh、install.sh=`38645def…`、provenance/archive 哈希与字段）。
- **Strict**（`-AuditLinuxInternals -ExpectCommit 9b504a93`）：**OK / findings 0**。
- **audit-packages**（tar/deb/rpm + SHA256SUMS-linux）：**OK / findings 0**；三包 manifest.commit=E4。
- **WSL rpm**：**23 PASS / 0 FAIL / 0 SKIP**；**clean-SDK** inventory（477 entries/464 libs/um 454/uuid 9/28-28）+ RunHello：**PASS**。
- **clean VM（E4 tar + 交付 install.sh；离线）**：verify 已跑完（qemu 结束），证据 `verify-c3-clean-vm-2026-12-23.{md,json,raw}` **待 verify 落库**（`verify-c3-full-audit` 记为“待/结果”）；**以 verify 落库结果为准**（本文件不代写 clean VM 通过）。
- verify 限制（P11 必列）：本地重打（非 GHA/未上传/dev-latest）；clean Win11 正式复测由 Lead/用户；VM 为 QEMU TCG 非物理；安装器与 tar 分离；IR-28 flake（非 E4）；回滚恢复树损坏负例仅 fixtures；D4 用户文件保留见 clean VM；不含真断电/物理/Windows 注入。

## 4. 给 independent P11 的核对索引（事实 + 证据位置）

| 核对项 | 事实/证据 |
|---|---|
| E4 身份/范围（D115/D117） | E4=`9b504a93`；E2→E4 17 文件（crates 仅 `tests/checks.rs`；无 `.github/`；无 B5 产品；无其他 crates）→ `docs/l6/repair-490-e4-precheck-2026-12-23.{md,json}`；E3 `f989ef49` 作废 |
| E4 CI | run `51314533415` = success（4 jobs 全绿）→ `docs/l9.5/candidate-c3-e4-gate-2026-12-23.md`、`verify-c3-full-audit`、`docs/l6/repair-491-*` |
| 10 项/一致性/sums | `Man大文件\candidate-c3-9b504a93`；`ARCHIVE-SHA256.json`；`verify-c3-10-consistency-2026-12-23.json`（PASS 14/0）；`SHA256SUMS` 6 行 / `SHA256SUMS-linux` 4 行 |
| install.sh 资产 | `38645def…`（33,373B）；= E4 = `28cecbb6` = verify 19/19 复测快照；在 6/4 行 sums；`ARCHIVE-SHA256.install_sh_sha256`；provenance `installer.sha256` |
| local-build 声明 | `ARCHIVE-README.md`、`LOCAL-BUILD.md`、`release-provenance.json`（local_build/run_id=local/run_url=""/kind/items_total=10）、`docs/l6/repair-491-*`；无 GHA run/未上传 dev-latest；Linux musl 交叉构建与 LLVM 来源差异已写明 |
| 审计 | verify `verify-c3-strict`（0 findings）、`verify-c3-audit-packages`（0）、`verify-c3-rpm-wsl-raw`（23/0/0）、clean-SDK（PASS）；repair 自检见 491 |
| clean VM | `verify-c3-clean-vm-2026-12-23.*`（verify 落库后）；E4 tar + 归档 install.sh（两 hash）；FI 19/19 主链；C+3 fresh/升级/回滚/卸载/零残留 |
| C+2 保留 / 无 B5 / 不静默改 | C/C+1/C+2 归档与候选未动；C+2 `be292d70` 保留为缺陷候选（不可 release-ready）；E4 非 B5 后代；无 E5 |
| IR-31/IR-32 闭合意见 | FI-FIND-01/02 修复（485，`28cecbb6`）+ verify clean VM 19/19（`6f169526`）+ C+3/E4 交付面（491/493）；**闭合意见由 P11 判**（不代签） |
| IR-34（E4 身份/branch manifest） | D117 声明覆盖：branch manifest/gate 仍 E3 期；以 E4 CI + 归档 README/logs/ARCHIVE-SHA256 + local provenance + main D115–D117 + verify E4 gate + P11 IR-34 覆盖；**不改 head、不加 E5** |
| 残余限制 | 本地重打；musl 交叉；LLVM 源；clean Win11 由 Lead/用户；QEMU 非物理；tar/installer 分离；IR-28 flake；回滚/D4 负例；不含真断电/物理/Windows 注入；**不写 release-ready/发布** |

## 5. 通知 / 待办

- **verify**：已完成全 10 项审计；**请落库 clean VM 证据（`verify-c3-clean-vm-*`）→ readiness/E4 gate/计数 → 交 P11**。
- **Lead**：已回填 491/E4（`4e88e263`）；**C+3 冻结/验收由 Lead/用户定**（当前未冻结/未发布）。
- **independent**：请按 §4 + 491/492/493 + verify `verify-c3-*` 做 **P11**（IR-31/32 闭合意见、IR-34、D116/D117 声明、残余限制）；不代签、不写全过/发布。
- **修复侧**：无新增可动待修；FI-FIND-01/02 已修+19/19；C+3/E4 本地归档已交付并被 verify 接受；其余（clean VM 落库/P11/Lead 冻结、F-02 余项、IR-29、临时目录/§18.8、H3、29FI）属 owner/verify/环境。**Gate-L 未过、无发布、1.0 未完成；C+2 不可 release-ready**。
