# 修复 484（新窗口 480–519 第 5 轮 / 项目 484）：C+2 适用性验证（E 树 + 修复两文件 clean apply）+ verify 482 清单 PASS + 交接停止（2026-12-23）

> 修复 AI 新窗口（480–519）第 5 轮；项目 **484**；goal 轮次 2/40。
> 本轮无新代码改动：验证 C+2 能否直接采用 `f56194ea` 的修复、核对 verify 对 482 资产的审计结果、交接 Lead/verify；随后按用户「没有待修就直接停止」停止并清空后续轮次。

## 1. C+2 适用性（实测；临时 worktree，不改任何分支/归档）

- `git worktree add --detach C:\tmp\c2-check 6881e9a3`（C+1 E 树，commit `6881e9a3` 存在）→ `git checkout f56194ea -- dist/package.ps1 dist/windows/clean-sdk-link-smoke.ps1`：
  - **exit 0、无冲突**；staged：`dist/package.ps1`（+18/−1）、`dist/windows/clean-sdk-link-smoke.ps1`（新增 219 行）= **2 files, +237/−1**。
  - 即 **C+2 = C+1 E 树 + 从 `f56194ea` 取这两个代码文件** 可直接应用；docs 可按 Lead 需要另取（不必须；`f56194ea` 里 docs 与 C+1 树的 docs 可能冲突，建议只取代码两文件 + 证据 JSON/MD 用 main 版）。
- 已写入 `Man大文件\f04-fix-482\REBUILD-INFO.md`（C+2 应用命令 + clean Win11 复测步骤）。
- 未做：C+2 构建/候选冻结（**Lead 决定**）；未改 E 树/归档；worktree 已删除。

## 2. verify 对 482 资产的复核（只读核对）

- `docs/l9.5/verify-f04-windows-uuid-lib-fix482-inventory-2026-12-23.json`：**verdict PASS**（对重建 full zip 的 SDK lib 清单/必需库/commit 的只读 inventory）。
- `docs/l9.5/verify-f04-windows-uuid-lib-rootcause-review-2026-12-23.md`：根因/28 lib/CI 未捕获与我方 482 一致；建议（不对 `um` 套 `d\.lib$`；显式 debug 清单；full 含 `um` 454；clean-SDK smoke/完整性断言）均已由 482/483 落实（`package.ps1` 显式 debug 清单 + 必需库守卫；`clean-sdk-link-smoke.ps1` + `-RequireAll28`；28/28 在 full zip 与 Inno 安装树）。
- verify 另建 `scripts/verify-clean-sdk-link-smoke.ps1`（verify 范围；与 `dist/windows/clean-sdk-link-smoke.ps1` 互补）→ C+2 审计可并用。

## 3. 修复侧状态（交接）

- **482**：`dist/package.ps1` 修（显式 debug 清单 + full 必需库守卫）、`dist/windows/clean-sdk-link-smoke.ps1` 新增、重建 full/Inno（post-C+1 验证构建；`Man大文件\f04-fix-482\`）、F2P/包审计/安装树验证。提交 `f56194ea`。
- **483**：28 release lib 逐项复核（旧 C+1 0/28；修复 full 28/28；Inno 安装树 28/28）+ `-RequireAll28`。提交 `bd28f3ed`。
- **修复侧可做已尽**。剩余（**owner/verify/环境**，非修复 AI 动作）：
  1. Lead 定 **C+2**（C+1 + 两代码文件）→ 重打 full/Inno/9 项/Strict/审计/provenance/归档；
  2. **clean Win11 full+Inno `lanc build hello` 复测**（Lead/verify；用 `Man大文件\f04-fix-482\` 或 C+2）；
  3. verify/independent 复核 IR-26/IR-27 → F-04/F-03 收口；
  4. 升级/回滚/持久 clean Windows/Inno 内部（F-04 余项）；F-02 余项（rpm 本地/断电/磁盘/离线/clean VM/arm64）；临时目录巡检为例行；§18.8/外部；DAP 长期（主线）。
- **不静默改 C/C+1**；C=`b1d569b8`/C+1 E=`6881e9a3` 归档未动；`dist/out` 未动；**Gate-L 未过、无发布、1.0 未完成**。
- 本轮无代码/文档改动提交（仅交接；`Man大文件\f04-fix-482\REBUILD-INFO.md` 追加 C+2 适用性；未入库）。

## 4. 停止说明（用户指示）

- 用户 2026-12-23 11:38：「重开 40 轮。如果没有待修的就直接停止」；goal 亦规定「若无待修可做或剩余全部被 owner/环境阻塞则如实报告并停止/清空后续轮次」。
- 截至本轮：修复侧待修（`dist/package.ps1` 误排修复 + 28-lib 确认 + clean-SDK smoke/断言）已完成并经 verify 清单 PASS；剩余全部属 Lead/verify/环境。**无修复侧待修可做 → 停止，清空后续轮次（goal 置 complete；无计划任务/后台 job）**。
- 若 C+2 构建或 clean Win11 复测出现新缺陷/需要修复，或需要我在 C+2 上重跑 clean-SDK/28-lib 断言 → 直接说/Lead 登记待修即可恢复。
