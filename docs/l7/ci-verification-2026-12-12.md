# CI 实跑评估（第 56 轮，2026-12-12）

> 冻结清单里"CI 矩阵文本已写、未在 GitHub 实跑"这一项的结论。

## 1. 现状

- 仓库有 `.github/workflows/ci.yml`（Windows / Linux x64 矩阵文本，含 fmt/clippy/test/bench）。
- **本机没有任何可跑 GitHub Actions 的环境**：`docker` 缺失、`act` 缺失、`vagrant` 缺失；
  `wsl.exe` 存在但**没装任何发行版**（`wsl -l -v` → "未安装用于 Linux 的 Windows 子系统"，
  安装需要管理员 + 重启）。QEMU 虚拟机（前几轮用的 Alpine）只能手工驱动，
  不能当 Actions runner。

## 2. 结论

**CI 不能在本次会话里"实跑"**，只能二选一：

1. **推到 GitHub 由 Actions 实跑**（推荐）：仓库已推 main，只要 Actions 启用，
   push 即触发；这需要用户侧在 GitHub 仓库确认 Actions 权限（本机无法代替）。
2. **本地近似**：在 Linux 宿主机上按 `ci.yml` 的命令跑一遍
   （`cargo fmt --check` / `clippy` / `test` / `scripts\check.cmd` 对应项），
   本轮没有这样的宿主机（只有 QEMU/Alpine 手工环境，且它没有 Rust 工具链）。

**诚实结论**：`ci.yml` 是文本产物，**未实跑**；不把它当"CI 已通过"。

## 3. 触发条件

- 用户在 GitHub 仓库 Settings → Actions 允许运行 + 一次 push；
- 或提供一台有 Docker 的机器（`act` 可本地复现 runner）。

## 4. 本机能做的替代证据（已有）

- `scripts\check.cmd` 本机 **exit 0 / 935 条**（fmt + clippy + test 的同一套命令）；
- Windows 宿主全部功能验证；Linux 宿主用 QEMU+Alpine 验证 CLI/LSP/build/run/install/deb
  （`docs/l7/linux-host-smoke-2026-12-12.md`、`docs/l7/deb-packaging-2026-12-12.md`）。
