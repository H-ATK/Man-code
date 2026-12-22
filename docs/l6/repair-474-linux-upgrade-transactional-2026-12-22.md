# 待修专项第 474 轮（修复 AI 新窗口 463–502 第 12 轮）：Linux `install.sh` 升级事务化（备份→回滚）+ 多版本升级/回滚 + 故障注入 smoke（2026-12-22）

> 修复 AI 新窗口（463–502）第 12 轮；项目 **474**；goal 轮次头 13/40。
> 来源：待修 **F-02 余项**：Linux 多版本升级/回滚 + `install.sh --force` 事务化（与 Windows 468/471 对齐）。
> 范围：`dist/linux/install.sh`（已装 manifest 校验 + 升级备份/失败回滚）、新增 `dist/linux/install-upgrade-smoke.sh`、文档 `docs/l7/release-fault-injection-smoke-linux.md`（§5）；**不碰核心/CI/主线 WIP**。

## 1. 发现的问题（旧 `install.sh`；旧代码实测，P0 类）

- **损坏的已装 `install-manifest.json` 未被拒绝**：`--uninstall` 下旧 `do_uninstall` 用 `sed` 解析出 0 条 → **静默删掉 manifest、exit 0**，产品文件全部残留且失去清单（以后只能手工清）；`--force` 升级同样静默继续 → 旧文件残留 + 新文件覆盖（混合状态）。
- **`--force` 升级无事务/回滚**：先删旧清单安装 → 再复制新包；复制期失败（目录/权限/IO/冲突）时旧安装已删、新版未装完。旧 smoke 实测：`newdir` 冲突导致升级 exit 1 后 **README=B、A-only 丢失、B-only/z-conflict 残留、manifest/bin 状态错乱**（A 被毁）。
- （对照：Windows D61 已在 470/471 做同类 fail-closed 与备份回滚；Linux 此前未做。）

## 2. 修（`dist/linux/install.sh`）

- **已装 manifest 形状校验**（`--uninstall` 与 `--force` 升级共用）：必须含 `"product": "man-lang"`、`"files"`、`"install_root"`；否则 `die "… is corrupt or not a Man install manifest; refusing to guess or delete anything…"`（exit 1，不删任何文件/manifest）。
- **升级事务化**（`--force`）：
  1. **先备份**旧 manifest + 旧清单内仍存在的文件/符号链接 → `$work/upgrade-backup/`（备份失败 → 中止且未改任何东西）；
  2. 再 `do_uninstall` 旧安装 → 复制新载荷（含 §473 的 `lib/`/根文件修复）→ 写新 manifest（`install_done=1`）；
  3. **EXIT trap 回滚**：`--force` 且未完成时 → 删除本次已复制文件/新建目录 → 从备份恢复旧文件与旧 manifest → 补回旧 profile 标记块（幂等）→ 输出 `rollback: previous install restored`（exit 码保留）；回滚自身失败 → `AUTOMATIC RESTORE FAILED; previous files kept at <backup>`（保留备份供手工）；成功则删备份；成功安装后 `install_done=1` 不触发回滚。
- 既有行为保留（manifest 最后删、用户文件保留、dirs 空才删、逃逸路径拒绝、`--modify-path` 标记块、幂等卸载）；成功升级输出 `backed up previous install (N files)`。

## 3. 新 smoke：`dist/linux/install-upgrade-smoke.sh`（WSL / POSIX sh；`--installer` 可换旧脚本对照）

- 夹具 A（0.1.0）/B（0.1.1）：`bin/lanc`、README、mans.toml/LICENSE/sbom/mans.lock/man-env.sh、`lib/man/llvm/bin/fake-llvm`、`targets/`、A-only/B-only、B 独有 `z-conflict.txt` 与 `newdir/file.txt`。
- 用例：① 装 A（文件/lib/根文件/用户文件）；② 升级 A→B（`--force`）→ 版本/载荷替换、A-only 清、B-only 加、用户文件保留；③ 回滚 B→A → 回到 A、B-only/z-conflict 清、A-only 回、用户文件保留；④ 损坏已装 manifest → `--uninstall`/`--force` 均 exit≠0 + 明确 corrupt 消息 + 文件/manifest 未删 + A 原样（还原 manifest 继续）；⑤ **真实冲突故障**（`{prefix}/lib/man/newdir` 放普通文件，B 需建目录）→ 升级中途失败 → exit≠0 + `previous install restored` + **A 原样**（README/lib 载荷/bin/A-only/用户文件、无 B-only/z-conflict/newdir 泄漏）；⑥ 回滚后卸载 → 产品文件删、用户文件保留、residue=1、二次卸载 no-op。

## 4. 验证（WSL Ubuntu；非 clean OS；POSIX sh）

| 运行 | 结果 |
|---|---|
| 新 `install.sh` × `install-upgrade-smoke.sh` | **ALL PASS**（1–6 全过） |
| 新 `install.sh` × 既有 `install-smoke.sh`（夹具；lib/根文件/升级/escape/modify-path/幂等） | **ALL PASS**（回归） |
| **旧 `install.sh`（`HEAD`）× 新 upgrade smoke** | **FAILED**：④ 损坏 manifest `--uninstall` **exit 0** 并删掉 manifest（"uninstalled…"）；⑤ 升级失败无回滚：README=B、A-only 丢失、B-only/z-conflict 泄漏、bin/manifest 错乱；⑥ 卸载失败、residue 20 项 |
| 真实 run-503 tar（`8a7c77e5`；166MB）WSL：安装 → `--force` 同版本重装 → 卸载 | 安装 exit 0；`--force` exit 0（`backed up previous install (16 files)`）；`--version`=commit `8a7c77e5`+LLVM 23.1.7；`doctor` **0 errors, 0 warnings**（干净安装树）；用户文件跨重装/卸载保留；卸载 residue=仅用户文件；二次 `nothing to uninstall` |

- **备注（D16 语义）**：把用户文件放进**包根** `$prefix/lib/man/`（如 `my-notes.txt`）后 `doctor` 报 `[FAIL] D16 便携包内容与 manifest 不一致：my-notes.txt（未列入 manifest 的额外文件）`（1 errors, 0 warnings）——这是包完整性检查的预期行为；卸载仍保留用户文件。建议用户数据放安装根之外（install root 的 `lib/man` 是包目录）。
- 文档：`docs/l7/release-fault-injection-smoke-linux.md` 增 §5。

## 5. 边界 / 余项（如实）

- WSL 非 clean OS/非 clean VM；**deb/rpm 安装/卸载/升级/回滚未测**；Linux 多版本升级/回滚为**夹具**演练（真实 tar 只做了同版本 `--force` 重装，单版本无真实旧版可回滚）；**硬断电/强杀**（无 journal；EXIT trap 不覆盖 `kill -9`）、**磁盘不足**（回滚路径未实测）、**权限/只读**未实测；离线/arm64/Fedora/clean VM 未做。
- Inno 卸载器损坏、Windows 硬断电/磁盘不足等 F-02 其它余项不变；候选 C 未冻结（F-03/D107）。
- 口径：**Gate-L 未过、无发布、1.0 未完成**；测试数不变（发布线安装器/文档）。

## 6. 待修清单同步

- **F-02 余项**：Linux tar 多版本升级/回滚 + `install.sh --force` 事务化已落（旧代码对照 FAILED）；**剩**：deb/rpm 安装/升级/回滚、clean Linux VM、离线、arm64；Inno 卸载器损坏、硬断电/强杀、磁盘不足回滚路径（Windows/Linux）。
- F-03（C 冻结+一致重发）、F-05 余项、F-04、临时目录卫生余项、§18.8、DAP 长期不动。

## 7. 主线 / 锁 / 清理

- 主线 B4-R6 完成（Linux 全量首绿 `a7ae78bf`；观察期未退出）；本轮无门/锁冲突；提交按 owner 校验取/放；未触碰主线/并行 WIP；`C:\tmp\old-install.sh`、`wsl-f03*.sh`、日志已清；`Man大文件\f03-linux-0c7224aa` 只读未改。
