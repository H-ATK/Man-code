# 待修专项第 473 轮（修复 AI 新窗口 463–502 第 11 轮）：F-03 Linux 预审（Lead 集=run 503/`8a7c77e5`）+ `install.sh` full 载荷/清单缺口修复 + WSL 实装（2026-12-22）

> 修复 AI 新窗口（463–502）第 11 轮；项目 **473**；goal 轮次头 12/40。
> 来源：待修 **F-03 余项（按 D107）**：Linux 3 资产本机 Strict、候选一致集；**F-02 余项**：Linux 安装/升级/回滚。
> 范围：`dist/linux/install.sh`（full `lib/` 与根文件漏装修复）、`dist/linux/install-smoke.sh`（夹具/断言）、`docs/l7/release-fault-injection-smoke-linux.md`、`docs/l7/release-candidate-assets-2026-12-22.md`（§5）、审计 JSON；**不碰核心/CI/主线 WIP**。

## 1. Lead 下载集来源校正（F-03/D107）

- `Man大文件\f03-linux-0c7224aa`（19:49–19:50 本地 = 11:49–11:50 UTC）3 资产 sha256：tar `44352886b179…`、deb `45fa32cfed29…`、rpm `bc9c91964509…`；与其 `SHA256SUMS-linux.new` 自洽（**文件与 sums 内部一致**）。
- 该 digest 集 **≠ run 502（`0c7224aa`）**（tar `1e25dd6d…`/deb `c3d0e2b1…`/rpm `e00d2d6a…`）→ **不是 `0c7224aa` 的 Linux 集**；对应 **run 503（head `8a7c77e5`，success，updated 11:48:15 UTC）** 的 Linux 上传窗口（Lead 下载时 dev-latest 正处于 run 503→run 506 之间）。
- dev-latest 之后又更新为 **run 506（head `a7ae78bf`，success，12:02:16 UTC）**：Linux tar `16d0475a…`/deb `80432b9d…`/rpm `596f18d0…`、full `c16bbe2a…`、Inno `14a0f63f…`、portable 仍 `baee3aba…`（12-12 旧）→ **仍非 D107 一致集**（portable 旧、无 provenance）。
- 结论：HANDOFF 20:0x 所写「与当前 dev-latest 新 sums/API 一致」在 19:5x（run 503）成立，**20:02 后 dev-latest 又变**；rolling dev-latest 是移动靶（IR-18/IR-19 实证）。**Lead 下载集只能作为 `8a7c77e5` 预审用，不得当 `0c7224aa` 候选/预审集**；候选 C 需 Lead 冻结（independent 意见：C > `a7ae78bf` 且含 `f32dc2ca` 等）后由 F-05/CI 重发一致集（含 portable+provenance）。

## 2. Linux 本机 Strict 预审（Lead 集 = run 503/`8a7c77e5`）

- 目录 `C:\tmp\f03-linux-audit`（3 资产硬链接 + 重算 `SHA256SUMS-linux` 3 行）→ `scripts\install-verify-artifacts.ps1 -ArtifactsDir … -Strict -Json docs\l6\repair-473-f03-linux-preaudit-2026-12-22.json`：**exit 0**、`findings=[]`、`sums_ok=true`（3 行全 match）、`unlisted=[]`、`verdict=OK (self-consistent …)`。
- 说明：仅 Linux 3 资产（无 zip）→ 无 `manifest.commit` 断言；JSON 的 `expect_commit` 为当时 git HEAD（不适用）；Linux 资产 commit 由 CI run 503（head `8a7c77e5`）与 WSL 实装 `lanc --version`（commit `8a7c77e5…`）证。

## 3. WSL 实装发现 2 个真实缺口（`dist/linux/install.sh`）→ 修复

- **(a) D53 full 载荷漏装**：`install.sh` 不复制包内 `lib/`（`lib/man/llvm/**`）→ 安装后 `$prefix/lib/man/bin/lanc` 找不到 exe-relative 捆绑 LLVM，回落到系统 LLVM：WSL（系统 clang 21.1.8）实测安装后 `--version` = **LLVM 21.1.8**、`doctor` **1 errors, 1 warnings**（同包在包目录 clean-env 为 23.1.7/0+0）。
- **(b) 包清单根文件漏装**：固定复制列表缺 `mans.lock`、`man-env.sh` → 补 `lib/` 后 `--version` 23.1.7，但 `doctor` `[FAIL] D16 (E-DOCTOR-MANIFEST) 便携包内容与 manifest 不一致：man-env.sh（文件不见了）、mans.lock（文件不见了）`（1 errors, 0 warnings）。
- **修**（`dist/linux/install.sh`）：复制 `$root_pkg/lib/` → `$libdir/lib/`（递归；`find` 记录目录/文件/符号链接）；复制**其它包根文件**（如 `mans.lock`/`man-env.sh`）与**其它非 bin/targets/lib 目录**；头注释更新；既有 D61 行为保留。
- `dist/linux/install-smoke.sh`：夹具加 `lib/man/llvm/bin/fake-llvm`、`mans.lock`、`man-env.sh`；断言安装/记录/卸载清除/无目录残留（新增 6 条 PASS）。

## 4. 验证（WSL Ubuntu；**非 clean OS**；系统 clang 21.1.8 在 PATH 中；run-503 tar 166MB 为真实 CI 产物）

| 状态 | `--version` | `doctor` | 备注 |
|---|---|---|---|
| 修前 | LLVM **21.1.8**（系统） | 1 errors, 1 warnings | lib 漏装；捆绑 LLVM 23.1.7 在包内未被使用 |
| 只补 `lib/` | commit `8a7c77e5` + LLVM 23.1.7 | 1 errors, 0 warnings | D16：`man-env.sh`/`mans.lock` 缺 |
| **修后** | commit `8a7c77e5` + **LLVM 23.1.7** | **0 errors, 0 warnings** | clean-env（`env -i HOME=… PATH=/usr/bin:/bin`） |

- 修后完整流程（真实 tar）：`install.sh --prefix <tmp>` exit 0 → `--version`/`doctor` 如上 → `new`/`--check`/`build`/`run hello` 全 exit 0 → 写用户文件 `lib/man/user-notes.txt` → `--uninstall` exit 0、用户文件保留、`lanc`/`install-manifest.json` 删除、residue 仅用户文件 → 再卸 `nothing to uninstall`（幂等）。
- `install-smoke.sh` 夹具（WSL）：**ALL PASS**（含 lib 载荷/额外根文件、`--force` 升级清 old-only、escape 拒绝、`--modify-path` 标记块、幂等卸载）。
- 文档：`docs/l7/release-fault-injection-smoke-linux.md`；`docs/l7/release-candidate-assets-2026-12-22.md` 加 §5。

## 5. 边界 / 余项（如实，不宣称完成）

- **WSL 非 clean OS/非 clean VM**；只测 tar 安装器；**deb/rpm 安装/卸载/升级/回滚未测**（WSL 无 rpm/rpmbuild；deb 未装）；**Linux 多版本升级/回滚未演练**（仅夹具 `--force` 升级）；**`install.sh --force` 仍是「先删旧再复制」**（失败事务回滚未做，与 Windows 471 前同类）；离线/arm64/Fedora/clean VM 未做。
- 候选 C 未冻结；dev-latest（run 506/`a7ae78bf`）仍非 D107 一致集；F-01 保持 `FIXED_AWAITING_REVIEW`。
- 口径：**Gate-L 未过、无发布、1.0 未完成**；测试数不变（发布线安装器/文档）。

## 6. 待修清单同步

- **F-03（按 D107）**：Linux 本机 Strict 预审已做（Lead 集=run 503/`8a7c77e5`，findings=0；**非候选**）；**剩**：Lead 冻结 C（> `a7ae78bf`，含 `f32dc2ca` 等）→ F-05/CI 重发一致集（同 C full/portable/Inno+Linux+SHA+provenance）→ 新 C 上全量 pre-audit/候选审计；dev-latest portable 旧/provenance 缺。
- **F-02 余项**：Linux tar 安装器 full 载荷/清单修复 + WSL 实装已做；**剩**：Linux 多版本升级/回滚与 `--force` 事务化、deb/rpm 安装/升级/回滚、clean Linux VM、离线、arm64；Inno 卸载器损坏、硬断电/强杀、磁盘不足回滚路径。
- F-04/F-05 余项/临时目录卫生余项/§18.8/DAP 长期不动。

## 7. 主线 / 锁 / 清理

- 主线 B4-R6 完成（Linux 全量首绿 `a7ae78bf`；观察期未退出）；本轮无门/锁冲突；提交按 owner 校验取/放；未触碰主线/并行 WIP；`C:\tmp\f03-linux-audit`、`wsl-f03*.sh`、日志已清；`Man大文件\f03-linux-0c7224aa` 只读未改。
