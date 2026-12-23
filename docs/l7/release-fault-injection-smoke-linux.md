# Linux tar 安装器（`dist/linux/install.sh`）：D53 full 载荷/包清单完整性修复 + WSL 实装冒烟（F-02 Linux 片；2026-12-22）

> 口径：**Gate-L 未过、无已发布版本、1.0 未完成**；本页为**预审/本机 WSL（非 clean OS）**证据；**不是候选/发布/clean-VM 通过**。
> 关联：`docs/l7/release-candidate-assets-2026-12-22.md`（F-03/D107）、`docs/l6/repair-473-f03-linux-preaudit-install-fix-2026-12-22.md`、`docs/l9.5/release-fault-injection-2026-12-22.md`（FI-B06/B10）、`dist/linux/install.sh`、`dist/linux/install-smoke.sh`。

## 1. 发现的两个真实缺口（`dist/linux/install.sh`；run-503 `8a7c77e5` full tar 实测）

1. **D53 full 载荷漏装**：`install.sh` 只复制 `bin/lanc` + 固定根文件 + `targets/`，**不复制 `lib/`**（`lib/man/llvm/**` 私有 LLVM/LLD）→ 安装后的 `$prefix/lib/man/bin/lanc` 找不到 exe-relative 捆绑 LLVM，回落到系统 LLVM；WSL（系统 clang 21.1.8）实测安装后 `--version` 显示 **LLVM 21.1.8**、`doctor` **1 errors, 1 warnings**（同一包在包目录内 clean-env 为 LLVM 23.1.7、0/0）。
2. **包清单根文件漏装**：`install.sh` 固定列表不含 `mans.lock`、`man-env.sh` → 安装后 `doctor` D16 `[FAIL] E-DOCTOR-MANIFEST 便携包内容与 manifest 不一致：man-env.sh（文件不见了）、mans.lock（文件不见了）`（1 errors, 0 warnings；补上 `lib/` 后仍存）。

## 2. 修（`dist/linux/install.sh`；仅发布线安装器）

- 复制 `$root_pkg/lib/` → `$libdir/lib/`（递归；`find` 记录所有目录/文件/符号链接 → 卸载零残留）；拷贝后安装布局 `$prefix/lib/man/lib/man/llvm/bin/*` 与 `lanc` 的 exe-relative 查找一致。
- 复制**其它包根文件**（如 `mans.lock`、`man-env.sh`，除已处理的 README/mans.toml/manifest.json/LICENSE/sbom/install.sh）与**其它非 bin/targets/lib 目录** → 安装树与包 `manifest.json` 一致（D16）。
- 头部注释同步；既有行为保留（manifest 最后删、用户文件保留、`--force` 升级清旧清单、`--modify-path` 标记块、races/reparse 安全）。
- `dist/linux/install-smoke.sh` 夹具扩展：新增 `lib/man/llvm/bin/fake-llvm`、`mans.lock`、`man-env.sh`；断言安装/记录/卸载清除/零目录残留。

## 3. 验证（WSL Ubuntu 22.04；**非 clean OS**；系统 clang 21.1.8 在 PATH 中）

| 运行 | 结果 |
|---|---|
| **修前** run-503 tar × `install.sh` → 安装后 clean-env `--version`/`doctor` | **LLVM 21.1.8（落到系统 LLVM）**；`doctor` 1 errors, 1 warnings |
| 只补 `lib/` 后 | `--version` → commit `8a7c77e5` + **LLVM 23.1.7**；`doctor` 1 errors, 0 warnings（D16 缺 `man-env.sh`/`mans.lock`） |
| **修后** run-503 tar × `install.sh`（真实 full 166MB） | 安装 exit 0；`--version` = `lanc 0.1.0 (commit 8a7c77e5…)` + **LLVM 23.1.7**；`doctor` = **0 errors, 0 warnings**；`new`/`--check`/`build`/`run hello` 全 exit 0；卸载 exit 0、用户文件保留、仅剩用户文件、再卸 `nothing to uninstall` |
| `install-smoke.sh` 夹具（含新断言） | **ALL PASS**（lib 载荷/额外根文件 安装-记录-卸载清除；`--force` 升级清 old-only；escape 拒绝；modify-path 标记块；幂等） |

> 边界：WSL **不是 clean OS/不是 clean VM**（系统有 clang 21.1.8；仅本机预审）；只测 **tar 安装器**；**deb/rpm 安装/升级/回滚未测**（WSL 无 rpmbuild/rpm；deb 未装）；**Linux `--force` 升级/回滚多版本演练未做**（`install-smoke.sh` 仅夹具升级）；离线/arm64/真机未做；候选 C 未冻结（见 F-03）。

## 4. F-02 Linux 余项（未做）

- Linux deb/rpm 安装/卸载/升级/回滚（clean env；dpkg/rpm --root）；tar 多版本升级/回滚（旧版→新版→旧版，数据保留）与 `--force` 失败回滚（当前仍是「先删旧再复制」，与 Windows 471 前同类）；
- clean Linux VM / Fedora-RHEL / 离线 / arm64；`install.sh` 的 `--force` 事务化（备份→失败回滚）未做；
- Inno 卸载器损坏、硬断电/强杀、磁盘不足（F-02 其它余项）。

## 5. 第 474 轮：升级事务化（备份→失败回滚）+ 多版本升级/回滚 + 故障注入 smoke

- **旧 `install.sh` 两类 P0 缺口（旧代码实测）**：① 损坏的已装 `install-manifest.json` 未被拒绝：`--uninstall` 静默删 manifest 且 exit 0（产品文件全留、失去清单）、`--force` 升级静默继续（混合状态）；② `--force` 先删旧再复制，复制期失败（冲突/IO）→ 旧安装已删、A 被毁（README=B、A-only 丢失、B-only 泄漏、bin/manifest 错乱）。
- **修**：已装 manifest 形状校验（`product=man-lang`/`files`/`install_root`；否则 `die "… corrupt or not a Man install manifest; refusing to guess or delete anything…"`，不删任何文件/manifest）；`--force`：**先备份**旧 manifest+旧清单内文件/符号链接 → 卸载旧 → 复制新载荷 → 写新 manifest；**EXIT trap 回滚**（删本次新文件/目录 → 恢复旧文件与旧 manifest → 补回旧 profile 标记块 → `rollback: previous install restored`；回滚失败 → `AUTOMATIC RESTORE FAILED; previous files kept at <backup>`；成功删备份、`install_done=1` 不触发回滚）。
- **新 smoke `dist/linux/install-upgrade-smoke.sh`**（WSL/POSIX sh；`--installer <path>` 可换旧脚本对照）：夹具 A(0.1.0)/B(0.1.1)；装 A → 升级 A→B（`--force`）→ 回滚 B→A → 损坏 manifest 拒绝（`--uninstall`/`--force` 均 exit≠0+明确消息+不删+A 原样）→ **真实冲突故障**（`lib/man/newdir` 放普通文件而 B 需建目录）→ 回滚 A 原样 → 卸载仅留用户文件、二次 no-op。
- **验证**：新 `install.sh` × upgrade smoke **ALL PASS**；× 既有 `install-smoke.sh` **ALL PASS**；**旧 `install.sh`（`HEAD`）× 新 smoke FAILED**（损坏 manifest 卸载 exit 0 删 manifest；升级失败无回滚 A 被毁；卸载失败 residue 20）；真实 run-503 tar（`8a7c77e5`）WSL：安装 → `--force` 重装（`backed up previous install (16 files)`，exit 0）→ `--version`=commit `8a7c77e5`+LLVM 23.1.7、`doctor` 0/0（干净树）→ 用户文件保留 → 卸载 residue=仅用户文件、二次 no-op。
- **D16 备注**：用户文件放**包根** `$prefix/lib/man/`（如 `my-notes.txt`）→ `doctor` 报 `D16 便携包内容与 manifest 不一致：my-notes.txt（未列入 manifest 的额外文件）`（1 errors）——包完整性检查预期行为；卸载仍保留用户文件。建议用户数据放安装根之外。
- **余项**：deb/rpm 安装/升级/回滚；真实旧/新两版本 tar 升级/回滚（夹具已做 + 真实同版本 `--force` 重装）；硬断电/`kill -9`（EXIT trap 不覆盖）、磁盘不足/只读回滚；离线/arm64/clean Linux VM。

## 6. 第 475 轮：deb 无 root 生命周期（装/升/降/卸）+ rpm 环境阻塞

- 方法（WSL；非 root、无 passwordless sudo）：`dpkg --force-not-root --force-script-chrootless --root=/tmp/debroot --log=… --force-depends -i/-r`（fake root 无 libc6 记录 → `--force-depends`；**非真实系统安装**）。
- **装** 0.1.0（真实 run-503 `man-lang_0.1.0_amd64.deb`）：exit 0、状态 `ii`；`/usr/bin/lanc`（launcher 硬编码 `/usr/lib/man-lang` → fake root 内不可直跑，真实系统一致）+ `/usr/lib/man-lang/bin/lanc`；解出 lanc 干净环境 `--version`=commit `8a7c77e5…`+**LLVM 23.1.7**、`doctor` **0/0**；包 manifest 0.1.0。
- **升级** 0.1.1（同 tar 本地 `make-deb.py --version 0.1.1` 夹具；仅 control 版本变，包内 manifest 仍 0.1.0）：`dpkg -i` exit 0、状态 0.1.1、lanc 23.1.7、0/0、用户文件保留。
- **降级/回滚** 0.1.1→0.1.0（`--force-downgrade`）：dpkg 警告 `downgrading`、exit 0、状态 0.1.0、manifest 0.1.0、0/0、用户文件保留。
- **卸** `dpkg -r`：exit 0；`/usr/bin/lanc` 与 `/usr/lib/man-lang` 均不存在、`dpkg -l` 无包、用户文件保留。
- **rpm**：**未测（环境阻塞）**：WSL 无 `rpm/rpmbuild/rpm2cpio/cpio` 且 `sudo` 需密码无法装；CI run 503 `linux-full` job 有 `rpm2cpio|cpio` + `rpm --root` 安装/查询/卸载断言（本地未验）。
- 余项：真实系统 deb 安装；真实两版 deb 升级/回滚；rpm 装/升/回滚；debian/rpm 卸载残留深测；clean Linux VM/离线/arm64。

## 7. 第 481 轮（post-C；F-01/IR-22）：Linux 包内 SBOM/许可一致性（与安装器相关部分）

> 口径：C=`b1d569b8` 已冻结、未动；本修复在 post-C `dist/linux/*`（**不是 C、不是发布**）；C+1 载体由 Lead 明早定。详见 `docs/l7/release-linux-sbom-2026-12-22.md`、`docs/l6/repair-481-linux-sbom-2026-12-22.md`。

- **缺口**：C 的 Linux tar/deb 有 `LICENSE`（MITNC-1.0）但**无 `sbom.spdx.json`**（IR-22/F-03/F-01 余项）；Windows full/portable 有 SBOM+LICENSE。根因：`package-full.sh` 不生成 SBOM；`make-deb.py` full 允许列表不含 sbom；`make-rpm.py` 只 `cp -a`（stage 无）；无元数据 fail-closed。
- **落点**：tar 根 `sbom.spdx.json` + `manifest.files` 含 sbom；deb `/usr/lib/man-lang/sbom.spdx.json` + `/usr/share/man-lang/sbom.spdx.json`（LICENSE 同两路径）；rpm 同（stage `cp -a` + compat）。格式与 Windows `dist/sbom.ps1` 逐字段一致（SPDX-2.3、`LicenseRef-MITNC-1.0`、`host/commit/llvm`、files=manifest−sbom、DESCRIBES+CONTAINS；name `…-portable` 同规则）。
- **安装器无需改**：`install.sh` 473 起已复制并记录 `sbom.spdx.json`（固定列表 + 其它根文件），安装后 `$prefix/lib/man/sbom.spdx.json` 与包 manifest 相对路径一致（D16 口径；真包 doctor 由 C+1 CI/F-04 实跑验证）。安装清单/卸载/升级回滚/`--force` 事务逻辑不变。
- **夹具更新（本轮）**：`install-smoke.sh`、`install-snapshot.sh`、`install-upgrade-smoke.sh`：LICENSE → MITNC 文本；SBOM → 真实 SPDX 形状（非 `{}`；upgrade 夹具 A=0.1.0/B=0.1.1 版本化）。新增断言：安装含 sbom 且 install-manifest 列出；升级 A→B 后 SBOM=B；回滚/中段故障回滚后 SBOM=A；卸载/快照后 sbom+LICENSE 清除/零残留。
- **验证（WSL；TEMP 夹具；非 clean OS/非真包/非候选）**：3 个 smoke **ALL PASS**（install-smoke 37 PASS；snapshot 14 PASS；upgrade 50 PASS）；`docs/l6/repair-481-*` 记录。**未**在真实 full tar/deb 上重跑安装（WSL 无真实新包；C+1 release + F-04 做）；**未**跑 rpm 安装（WSL 无 rpm）。

## 8. 第 485 轮：FI-FIND-01/02 修复（payload 校验 + ENOSPC 半装清理/强制清理）

- **`install.sh`**：进入前 `verify_package_payload`（包 `manifest.json` 的 `files`：path/bytes/sha256；必须非空且含 `bin/lanc`；损坏/截断 → rc=1 且旧安装不动）；复制后 `verify_installed_tree`（本次文件 sha256 + 安装的 `lanc --version` 自检；失败→升级回滚/fresh 清理）；回滚恢复树对照旧 manifest 校验（不符→`AUTOMATIC RESTORE FAILED`，**保留备份/work**）；fresh 失败 `cleanup_fresh`（删 `$libdir`/`$bindir/lanc`/创建目录/空 root/profile 块；用户文件保留）；半装（无 manifest）plain `--uninstall` 拒绝并给指引 → `--uninstall --force` / `--clean-partial` 显式清理（产品路径外用户文件保留）。
- **测试（WSL；fixtures 带真实 `files` 哈希）**：`install-smoke.sh` **ALL PASS（57）**；`install-upgrade-smoke.sh` **ALL PASS（70）**（新增 1b 损坏 incoming 拒绝/A 完整、5c 旧 payload 损坏→回滚校验失败+备份保留+手工恢复、7 半装清理）；旧 installer（HEAD `cfb3e59e`）对照：15F / 13F；真实 C+2 tar（`be292d70`，15 文件/600MB）**22 PASS/0 FAIL**：0B `bin/lanc` `--force` 拒绝 rc1（旧安装完整可运行）、有效包恢复、fresh 损坏拒绝无安装、`ulimit -f` 复制失败（≈ENOSPC）清理无半装、半装强制清理。
- **边界**：WSL 非 clean VM；ENOSPC 以 `ulimit -f`（SIGXFSZ）模拟；**verify clean VM 复测**（真 ENOSPC/FI-D01/B08）待做；C+2 含旧 installer → 不可 release-ready；C+3 由 Lead/用户定；不静默改 C/C+1/C+2。证据 `docs/l6/repair-485-fi-find-01-02-install-sh-2026-12-23.md`。
