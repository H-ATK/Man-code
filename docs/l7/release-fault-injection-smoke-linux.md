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
