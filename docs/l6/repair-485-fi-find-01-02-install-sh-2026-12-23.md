# 修复 485（新窗口 485–524 / 项目 485）：FI-FIND-01（P0）`install.sh` payload 校验 + FI-FIND-02（P1）ENOSPC 半装清理/强制清理（2026-12-23）

> 修复 AI 新窗口（485–524）第 1 轮；项目 **485**；goal 轮次 1/40。
> 来源：**FI-FIND-01（P0；D01；IR-31）/ FI-FIND-02（P1；B08；IR-32）**——independent P10 初步定级、verify 29 FI Linux clean VM（C+2 E2=`be292d70`）实测（`docs/l9.5/verify-fi-linux-vm-2026-12-23.md`、`docs/l9.5/independent-review-p10-fi-findings-2026-12-23.md`）；Lead 17:35 恢复派单（owner=repair）。
> 范围：`dist/linux/install.sh`（校验/清理/回滚校验/强制清理）、`dist/linux/install-smoke.sh`、`dist/linux/install-upgrade-smoke.sh`（fixtures 带 `files` 哈希 + 新 FI 用例）；证据/索引/验收/待修/文档；**不碰 C/C+1/C+2 归档/候选、不碰 crates/CI/主线 WIP**；不静默改候选（C+3 由 Lead/用户定）。

## 1. 根因（实测）

### FI-FIND-01（P0）——升级/回滚不校验 payload → 静默损坏安装

- `install.sh` 把 `bin/lanc`/`lib/`/根文件直接 `cp` 到 prefix；`record_file` 只对**源**算 sha 写入 install-manifest，从不与包内 `manifest.json` 的 `files`（path/bytes/sha256）比对。
- 复现（verify clean VM + 本机 WSL 真实 C+2 tar）：把包内 `bin/lanc` 截为 0 字节（tar 结构有效）→ `install.sh --force` **rc=0 照装**；安装后 0 字节 `bin/lanc` 被 bash 当空脚本执行 → `lanc --version` **无输出 rc=0**、`doctor` rc=0 无输出 → **静默损坏安装**（非 fail-closed）。
- 连带问题：回滚恢复后不校验恢复树；回滚失败时消息称「previous files kept at `$work/upgrade-backup`」，但 `on_exit` 随后 `rm -rf "$work"` 把备份删掉（恢复路径实际不存在）。

### FI-FIND-02（P1）——fresh 安装 ENOSPC 留半装且无法安全卸载

- fresh 安装中途失败（verify clean VM 220MB 磁盘满 `cp: No space left on device`）→ `set -e` 退出；`on_exit` 只清 `$work`，**不清理已写入的 `prefix/lib/man`**（`bin/`、`lib/`、LICENSE、README、manifest.json，但无 install-manifest.json）。
- 随后 `--uninstall`：无 manifest 且 `lib/man/bin/lanc`/`bin/lanc` 存在 → `die "Refusing to guess..."`；`--force` 也要求 manifest → 同样拒绝；只能手工 `rm -rf`。

## 2. 修（`dist/linux/install.sh`，POSIX sh；+~240 行）

1. **`verify_package_payload`（FI-FIND-01，改动前执行）**：解析 `manifest.json` 的 `files`（`{"path":"...","bytes":N,"sha256":"..."}`，紧凑/美化均可；`tr -d ws` + `grep -o` + `sed`）→ 要求列表非空、含 `bin/lanc`、路径安全（非绝对/无 `..`）；逐文件校验 **存在 + 字节数 + sha256**；任何一项失败 → `error: payload validation failed: <rel> ...` 并 `die`（rc=1），**不备份/不卸载/不复制**（旧安装原样）。成功打印 `payload validation: N files verified against manifest.json (sha256+bytes; includes bin/lanc)`。
2. **`verify_installed_tree`（复制后、写 manifest 前）**：对本次 `work/files.tsv` 每个 file/symlink 校验存在与 sha256（复制正确性），并运行 `"$libdir/bin/lanc" --version` 自检（须 exit 0 且输出非空；失败打印 `post-install self-check: ...`）；失败 → 升级走回滚、fresh 走清理（`post-install verification failed; ...`）。
3. **回滚校验（FI-FIND-01 回滚侧）**：`rollback_upgrade` 恢复后用 `verify_tree_against_manifest` 对照**旧 manifest** 校验恢复树；不匹配 → `rollback: restored tree verification failed` → `AUTOMATIC RESTORE FAILED`；`on_exit` 发现 `rollback-fail` 标记则**保留备份/work 目录**并打印路径（不再删除），供手工恢复。
4. **fresh 失败清理（FI-FIND-02）**：`cleanup_fresh`（`existing=0 && install_started=1 && install_done!=1` 时由 EXIT trap 调用）：移除本次记录的 profile 块、`$libdir`（rm -rf）、`$bindir/lanc`、本次创建的目录（`dirs.tsv` 最深先 `rmdir`）、`root_created=1` 时的空 prefix；打印 `cleanup: partial fresh install removed (user files kept)`；若仍残留则提示 `install.sh --uninstall --force --prefix ...`。
5. **半装/未知安装的显式强制清理（FI-FIND-02）**：`--uninstall` 无 manifest 且检测到半装痕迹（`lib/man/bin/lanc`、`bin/lanc`、`lib/man/manifest.json`、`lib/man/{bin,lib,targets}`）→ 仍**拒绝**（默认安全），提示 `Re-run with --uninstall --force (or --clean-partial)`；`--uninstall --force`（或新别名 `--clean-partial`）→ 明确列出并删除 `$libdir`（递归）与 `$bindir/lanc`，`rmdir` 空的 `$root/lib`/`$bindir`；**产品路径之外的用户文件保留**；删除不完全则报错要求手工处理。
6. **状态机**：`existing`（检测到旧安装）/`upgrade`（已进入升级备份）/`install_started`（已开始改盘）；`on_exit` 仅在已改动时回滚/清理；验证失败（`existing=1`/未开始）→ 不动旧安装。旧 manifest 损坏仍拒绝（`corrupt or not a Man install manifest`）；`--uninstall` 语义/安装清单格式/路径逃逸防护不变。
7. 帮助文本（`usage` 用 awk 打印 `set -eu` 之前的头注释）更新：`--uninstall --force`、`--clean-partial`、payload 校验/清理说明。

## 3. 测试（WSL Ubuntu 24.04，`sh`=dash；新 installer）

### 3.1 fixture smokes（fixtures 升级：包 `manifest.json` 带真实 `files`（path/bytes/sha256））

| 运行 | 结果 |
|---|---|
| `dist/linux/install-smoke.sh`（新，57 检查） | **ALL PASS**：含 ① payload validation / post-install+self-check 输出；② 损坏 incoming `bin/lanc`（0B）→ 拒绝、**无任何安装**、用户文件不动；损坏 README → 拒绝；`files: []` 未校验 manifest → 拒绝；③ fresh 复制失败（`ulimit -f` → SIGXFSZ，rc153）→ `cleanup`、无半装/空目录、用户文件保留；④ 半装（无 manifest）：plain `--uninstall` 拒绝并给指引 → `--uninstall --force` 清理、`--clean-partial` 别名清理、产品路径外用户文件保留 |
| `dist/linux/install-upgrade-smoke.sh`（新，70 检查） | **ALL PASS**：原有安装/升级/回滚/损坏 manifest/复制冲突回滚/卸载**全部回归**；新增 1b（损坏 incoming `bin/lanc`/README → `--force` 拒绝、A 完整且 lanc 可运行）；5c（**旧 payload 损坏** + 升级失败 → 明确 `AUTOMATIC RESTORE FAILED`、**备份保留**、手工恢复旧状态（坏 README 仍被标出）+ 以已知good README 收尾）；7（半装强制清理） |
| **旧 installer 对照**（`HEAD cfb3e59e`；新 smoke） | install-smoke **42 PASS / 15 FAIL**（无校验、损坏 `bin/lanc` rc0 被装、半装残留、无强制清理）；upgrade-smoke **57 PASS / 13 FAIL**（损坏 incoming 被接受 rc0、A 被破坏）→ F2P |

### 3.2 真实 C+2 Linux tar（`candidate-c2-be292d70`；15 manifest 文件；~600MB；WSL）

**22 PASS / 0 FAIL**（`docs/l6/repair-485-fi-find-01-02-tests-2026-12-23.json` + 原始日志 `...-logs-2026-12-23.txt`）：

- **A 正常 fresh**：`payload validation: 15 files verified`；安装 ~3s；`post-install verification: ... self-check: lanc 0.1.0 (commit be292d70…)`；安装后 `lanc --version`=commit `be292d70…`、`doctor` **0 errors, 0 warnings**。
- **B FI-D01**：包内 `bin/lanc` 截 0B → `--force` **拒绝 rc1**（`payload validation failed: bin/lanc is 0 bytes, manifest says 4212080`）；旧安装完整（`lanc --version` 仍 `be292d70`、README 在）；B2 恢复有效 lanc 后 `--force` → exit 0 且重新校验。
- **C**：fresh + 损坏 lanc → 拒绝、**无 `lib/man`/`bin/lanc`**。
- **D FI-B08**：fresh 复制失败（`ulimit -f 131072` 使 282MB `clang` 写入失败 ≈ ENOSPC 路径；rc153）→ `cleaning up partial fresh install`、**无半装**、`user-keep.txt` 保留。
- **E**：半装（删 install-manifest 模拟中断）→ plain `--uninstall` 拒绝并给指引；`--uninstall --force` → 清理 `lib/man`/`bin/lanc`、产品路径外用户文件保留。

## 4. 边界 / 如实

- 本机为 **WSL**（非 clean VM）；ENOSPC 以 **`ulimit -f`（SIGXFSZ/EFBIG）** 走同一复制失败路径模拟（非真磁盘满）；**verify clean VM 复测（真 ENOSPC/FI-D01/B08 口径）待做**。
- **C+2（E2=`be292d70`）含旧 `install.sh` → 不可 release-ready**；本修复为 post-C+2（**不静默改 C/C+1/C+2**）；**C+3 待 Lead/用户定**（C+3 = C+2 + 本 `install.sh` + smokes/docs；重打 Linux 3 项/deb/rpm + 9 项/Strict/审计/provenance/归档 → verify clean VM 复测 → independent/Lead 复核 IR-31/IR-32 → P11）。`install.sh` 不在 tar 内（verify 用仓库 installer + tar 测试）；C+3 源树需包含新 `dist/linux/install.sh`。
- 新增行为：`--version` 自检要求安装的 `lanc` 能在本机执行（跨架构/glibc 不兼容安装会 fail-closed 并清理/回滚，属预期）；`--uninstall --force`/`--clean-partial` 会删除 `$libdir` 递归内容（明确提示；产品路径外用户文件保留）；旧代码对照用于 F2P；`manifest.json` 无 `files` 列表的旧包会被拒绝（C/C+1/C+2/run-503 均有 files ✓）。
- 未改 deb/rpm 安装器/Inno/Windows/核心/CI；F-02/F-03 仍 OPEN；IR-29/31/32 待 verify/independent；**Gate-L 未过、无发布、1.0 未完成**。

## 5. 待修 / 交接

- **FI-FIND-01（P0）/ FI-FIND-02（P1）**：**485 修复侧完成**（修复+smoke/真实 tar 验证+F2P+证据）；**剩（owner/verify/环境）**：verify clean VM 复测（真 ENOSPC、FI-D01/B08）→ independent/Lead 复核 IR-31/IR-32 → **C+3 决策/重建**（Lead/用户）→ P11；F-02/F-03 收口；IR-29/临时目录/§18.8 等余项不动。
- 交付：`dist/linux/install.sh`（修）、`install-smoke.sh`/`install-upgrade-smoke.sh`（fixtures+新用例）、证据 `docs/l6/repair-485-*`、`docs/l7/release-fault-injection-smoke-linux.md` §7、`docs/l7/release-candidate-assets-2026-12-22.md` §9、待修/索引/验收。
- 提交：等主线 B5-R25 门结束（lock owner `mainline B5-R25 E01/E02 evidence + backfill 17:39:09`；D91 门中只读）；只 add 自己文件；不碰 crates/CI/主线 WIP。

## 6. 追加（486）：交付 hash 确认 + verify clean VM 复测 19/19 PASS

- 485 提交：**`28cecbb6`**（18:14 push）；`dist/linux/install.sh` sha256 **`38645def84d79e5476d32696fb871fb8a3419ebc6a94e2e71ed9c2cd2fb382a1`** = verify clean VM 复测快照 `install-new.sh` sha256 前缀 `38645def`（逐字节一致）；`install-smoke.sh` `5989103a…`、`install-upgrade-smoke.sh` `f2cae6d7…`。
- verify **clean VM 19/19 PASS**（`6f169526`；`docs/l9.5/verify-fi-fix-retest-2026-12-23.*`）：真 220MB loop ENOSPC → 自动清理无半装（D1）；旧 installer 基线复现半装（D2，F2P）；损坏 incoming/old payload（0B lanc/README 篡改）`--force` 拒绝 rc1 且旧安装完整可运行（B1/B3/B4）；有效 C+1↔C+2 升级/回滚/卸载回归（B2/B5/B6/C3）；半装 plain 拒绝 → `--uninstall --force`/`--clean-partial` 清理（D3/D4/D5）；损坏 manifest 拒绝（E1）；非 root `/opt` 拒绝（E2）；modify-path 成对（E3）。
- 边界：VM 为 QEMU TCG 非物理；复测快照=交付（已确认）；FI-FIND-01 回滚恢复树损坏负例未在真 tar 注入（fixtures 5c 覆盖）；不含 Windows/F-02 余项。
- 详见 `docs/l6/repair-486-fi-retest-confirmation-2026-12-23.md`。
