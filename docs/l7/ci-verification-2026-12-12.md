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

## 5. 静态复核（2026-12-12 第 58 轮）

- **YAML 语法已校验**：`python -c "import yaml;yaml.safe_load(...)"` 通过；
  job=`test`，矩阵 `windows-latest` + `ubuntu-latest`。
- **静态审出的风险（未实跑，写进 `ci.yml` 头部注释）**：935 条测试是 Windows oracle
  （clang 产 Windows PE 直接执行），**`cargo test --workspace` 在 ubuntu-latest 上预期会红**，
  尽管工具链在 Linux 上能构建、能跑 CLI/构建/安装。Linux 侧证据仍是 QEMU/Alpine 记录。
- **处置**：不在未裁决前擅自把 Linux 测试步骤"跳过/continue-on-error"（那等于假装绿）；
  该口径由 **OQ-U-01** 裁决（提案 A = Linux 只跑构建+CLI/构建/安装冒烟；提案 B = 移植测试驱动到 1.x）。
- 工作流文本保持诚实：头部注释即记录，等 OQ 裁决后再改步骤。
## 6. 裁决与落地（2026-12-12，用户）

- **OQ-U-01 = 提案 A**：Linux 只跑构建 + CLI/构建/安装冒烟；全量测试保持 Windows-only；1.x 再移植。
  `ci.yml` 已改：`Clippy`/`Tests` 加 `if: runner.os == 'Windows'`；Linux smoke 扩到
  `--version`/doctor/`new`/`--check`/`--emit-ir`/`fmt`/`build`/运行。
- **OQ-U-02**：1.0 只要求确定性 fuzz 绿，coverage-guided 放 1.x。
- 改动后 YAML 已用 PyYAML 重新校验通过。
## 7. release.yml 草案（Linux full 发布，2026-12-12）

- 新增 `.github/workflows/release.yml`（PyYAML 校验通过，job=`linux-full`）：ubuntu runner 装
  clang/lld/llvm → `cargo build -p lanc` → `package-full.sh`（私有 LLVM 打进包）→ 简单 doctor 冒烟
  → `gh release upload dev-latest`（带 `--clobber` 替换；SHA256SUMS 用 `SHA256SUMS-linux` 避免覆盖
  Windows 的 SHA256SUMS）。
- **未实跑**（仓库 Actions 未启用）；作用是把"Linux full tar 无法从 Windows 发布"这条路补上。
- 手动触发 `workflow_dispatch`，不建版本 tag、不 bump 版本（D52）。