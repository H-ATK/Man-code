# 修复 491（新窗口 485–524 / 项目 491）：C+3/E4 本地重打 6 包 + 第 10 项 install.sh + 归档 `candidate-c3-9b504a93`（D116/D117；2026-12-23）

> 修复 AI 新窗口（485–524）第 7 轮；项目 **491**；goal 轮次 3/40。
> 来源：**D115/E4**（`9b504a93`，E3 作废）、**D116**（本地重打 fallback 授权：repair 本地构建 6 包 + install.sh 第 10 项；local-build provenance 不冒充 GHA；归档 `candidate-c3-9b504a93`）、**D117**（E4 head 固定、不新增 E5；身份/计数以 E4 CI/归档/README/logs/local provenance/main D115–D117/verify E4 gate/P11 IR-34 覆盖）。
> **前提已满足：E4 CI run `51314533415` = completed/success（linux-full / test ubuntu-arm / ubuntu-latest / windows-latest 全绿；updated 19:07:47）。**
> 结果：**C+3/E4 本地归档 `Man大文件\candidate-c3-9b504a93` 已产出**（10 项 + `ARCHIVE-SHA256`/README/审计/本地构建日志）；**待 verify**（Strict/audit/clean-SDK/WSL rpm/clean VM）→ **independent P11** → Lead 冻结。**不是 release-ready/未发布**。

## 1. 归档（`Man大文件\candidate-c3-9b504a93`；10 项 + 证据；完整 sha 见 `ARCHIVE-SHA256.json`）

| 项 | bytes | 备注 |
|---|---|---|
| `man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip` | 153,577,381 | 477 entries；manifest.commit=E4、llvm=23.1.7、kind=portable-zip-full、crt=bundled、files=476 |
| `man-lang-0.1.0-x86_64-pc-windows-msvc-portable.zip` | 1,772,127 | 7 entries；commit=E4、kind=portable-zip、files=6 |
| `ManLang-Setup-0.1.0-x64.exe` | 91,195,647 | full Inno（E4 full stage）；本地 `inno-smoke -Full` **ALL PASS**（141s） |
| `man-lang-0.1.0-linux-x86_64-full.tar.gz` | 174,092,736 | manifest.commit=E4、llvm=23.1.7、15 files、kind=portable-tar-full；**不含 install.sh**（tar 17 文件） |
| `man-lang_0.1.0_amd64.deb` | 172,912,320 | `make-deb.py --full-tree`（STRUCT_OK） |
| `man-lang-0.1.0-1.x86_64.rpm` | 129,349,747 | `make-rpm.py --full-tree`（STRUCT_OK；sha256 `d51b8ea7…`） |
| `install.sh` | 33,373 | **第 10 项**；sha256 **`38645def84d79e5476d32696fb871fb8a3419ebc6a94e2e71ed9c2cd2fb382a1`**（= repair-485 交付 = verify 19/19 复测快照；E4 内未变） |
| `SHA256SUMS` | 592 | **6 行**：full/portable/Inno/deb/rpm/install.sh（逐行匹配 ✓） |
| `SHA256SUMS-linux` | 372 | **4 行**：tar/deb/rpm/install.sh（逐行匹配 ✓） |
| `release-provenance.json` | 12,319 | commit=E4；`local_build=true`；`kind=local-rebuild-candidate`；`ci.run_id=local`、`run_url=""`；assets=9、`items_total=10`、sums_ok=true、unlisted=[]、installer sha；audit findings=0 |
| 证据（非 10 项） | — | `ARCHIVE-SHA256.json`（files=10，逐项sha/bytes核验 ✓）、`ARCHIVE-README.md`、`LOCAL-BUILD.md`、6 包构建日志 + `smoke-wsl-e4-tar-installer.log`、`inno-smoke` 日志、`install-verify-artifacts*.json`/logs、`postprocess-step.log` |

- 10 项 = 9 资产 + `release-provenance.json`；**provenance.assets=9**（不能包含自身哈希），`items_total=10`（D116/D117 中“assets=10”按 10 项合计理解；已在 README/JSON 注明）。
- 归档位置为本机 `Man大文件`（D116 本地重打；**未上传 dev-latest**、无 GHA run；`release_run=local`）；verify 直接从此归档取 10 项。

## 2. 本地构建（E4 `9b504a93` worktree `C:\tmp\e4-tree`；详见归档 `LOCAL-BUILD.md`+日志）

- Windows：`package.ps1 -Full`（内部 `RUSTFLAGS=-C target-feature=+crt-static` + `MAN_COMMIT=E4` 构建 static-CRT lanc；62s）→ full zip；`-SkipBuild` → portable（3s）；`-Full -SkipBuild -KeepStage` → re-stage（27s）；`ISCC /DAppVersion=0.1.0 dist\windows\inno.iss`（137s）→ Inno。
- Linux：E4 `lanc` **musl static 交叉构建**（Windows host：`cargo build --release --target x86_64-unknown-linux-musl -p lanc`，`MAN_COMMIT=E4`，`RUSTFLAGS=-C linker=rust-lld`；29s；4.13MB；`--version`=commit E4）；`package-full.sh`（`LANC=<E4 musl lanc>`、`LLVM_BIN`=C+2 捆绑 LLVM 23.1.7 工具解出、`MAN_COMMIT=E4`）→ tar；解压 tar 为 `stage-full` → `make-deb.py` / `make-rpm.py`（WSL：python3/dpkg-deb/rpmbuild）。
- 本机 smoke：
  - Windows `inno-smoke.ps1 -Full` → **ALL PASS**（clean-PATH doctor/hello、bundled LLVM/CRT、卸载零残留、PATH 恢复、HKCU/Start Menu 清理）。
  - WSL（**归档 tar + 交付 install.sh**）：tar lanc `commit 9b504a93…` + `LLVM 23.1.7`；tar 17 文件 / **install.sh 不在 tar**；`install.sh --prefix` rc0（`payload validation: 15 files`）；安装后 lanc commit E4；**doctor 0 errors, 0 warnings**；损坏 incoming（0B `bin/lanc`）`--force` **rc1 拒绝**（E4 安装完整可运行）；卸载仅留用户文件；hello build/run rc0；最终卸载零残留。

## 3. 审计/一致性（本机）

- `install-verify-artifacts -ArtifactsDir <10项源目录> -ExpectCommit 9b504a93 -Strict` → **exit 0 / findings 0**（`install-verify-artifacts.json`）。
- 对归档目录（含 README/ARCHIVE/日志 extras）同审计 → **exit 0 / findings 0**；仅 `unlisted-local` 为 extras（README/ARCHIVE/日志），非 finding。
- 归档 10 项 sha/bytes = `ARCHIVE-SHA256.json`；`SHA256SUMS` 6 行 / `SHA256SUMS-linux` 4 行逐行匹配；provenance = 归档/实际一致；install.sh `38645def…` = verify 复测/交付 hash。
- 本地构建证据：`docs/l6/repair-491-c3-e4-local-rebuild-2026-12-23.json`（含 E4 CI run/jobs、归档文件 sha、构建/smoke 摘要、边界）。

## 4. 待 verify / independent / Lead（D116/D117）

- **verify**：从 `Man大文件\candidate-c3-9b504a93` 取 **10 项交付面** → `install-verify-artifacts -Strict -AuditLinuxInternals -ExpectCommit 9b504a93`/`audit-packages`/clean-SDK/WSL rpm → **clean VM：E4 tar + 归档 `install.sh`（两 hash）** → FI-FIND-01/02 **19/19 主链** + C+3 fresh/升级/回滚/卸载/零残留 → `verify-c3-*`/readiness/E4 gate/计数（**D117：以 E4 CI/实测为准，不假定 1753/1749、不冒充 1771**）→ 交 P11。
- **independent P11**：核 E4 diff 仅允许项（checks.rs test-only + repair-485 delta + 证据；无 B5 产品/其他 crates/CI；见 490 预核）、E4 CI success、**本地重打声明**（D116：run_id=local、无 GHA run/run_url、未上传 dev-latest、归档本地路径、Linux musl 交叉构建/LLVM 源差异）、install.sh hash、10 项/两 hash、C+2 保留、IR-31/IR-32 闭合意见、IR-34（E4 身份/分支 manifest E3 期；D117 声明）、残余限制；**不写 release-ready/发布**。
- **Lead**：冻结/验收；C+3 未冻结/未发布；**Gate-L 未过、无发布、1.0 未完成**；C/C+1/C+2 保留；C+2 不可 release-ready。
- 边界/如实：本地重打在 main 的 `dist/c3_postprocess.ps1`（D116 本地模式）与 `dist/provenance.ps1 -LocalBuild` 完成（**E4 树保持 `9b504a93` 固定、不新增 E5**；工具在主线的变更按 D114 收口工具变更记录，见 491 提交）；Linux `lanc` 为 Windows 上 musl 静态交叉构建（GHA 为原生 glibc 构建）；Linux 打包用 LLVM 23.1.7 工具来自 C+2 捆绑 LLVM 分发包解出（`LLVM_BIN`）；均为**已声明本地差异**，P11 按声明审。
